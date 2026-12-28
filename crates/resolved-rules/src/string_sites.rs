//! Small shared syntax and evidence helpers for string call rules.
use ra_ap_syntax::{
    AstNode, SyntaxNode, TextRange,
    ast::{self, HasArgList},
};
use whippy_candidate::Candidate;
use whippy_evidence::{Answer, Ask, Constant, Facts, StandardVariant, StringFact, Want};
use whippy_levels::Lint;

pub struct Site {
    pub lint: &'static Lint<'static>,
    pub range: TextRange,
    message: &'static str,
    requirements: Vec<Requirement>,
}

#[derive(Clone, Copy)]
pub(crate) enum Requirement {
    Fact(TextRange, StringFact),
    ConstantOne(TextRange),
    StandardVariant(TextRange, StandardVariant),
}

impl Requirement {
    fn question(self) -> Ask {
        match self {
            Self::Fact(range, fact) => crate::ask(range, Want::StringFact(fact)),
            Self::ConstantOne(range) => crate::ask(range, Want::DirectConstant),
            Self::StandardVariant(range, variant) => {
                crate::ask(range, Want::StandardVariant(variant))
            },
        }
    }

    fn holds(self, facts: &Facts) -> bool {
        let question = self.question();
        match self {
            Self::Fact(..) => facts.holds(question.span, question.want),
            Self::ConstantOne(_) => matches!(
                facts.answer(question.span, question.want),
                Some(Answer::Constant(Constant::Integer(1)))
            ),
            Self::StandardVariant(_, _) => matches!(
                facts.answer(question.span, question.want),
                Some(Answer::Holds(true))
            ),
        }
    }
}

impl Site {
    pub(crate) fn new(
        lint: &'static Lint<'static>,
        range: TextRange,
        message: &'static str,
        requirements: impl IntoIterator<Item = Requirement>,
    ) -> Self {
        Self {
            lint,
            range,
            message,
            requirements: requirements.into_iter().collect(),
        }
    }

    pub fn questions(&self) -> impl Iterator<Item = Ask> + '_ {
        self.requirements.iter().copied().map(Requirement::question)
    }

    #[must_use]
    pub fn check(&self, facts: &Facts) -> Option<Candidate> {
        self.requirements
            .iter()
            .all(|requirement| requirement.holds(facts))
            .then_some(Candidate {
                lint: self.lint,
                range: self.range,
                message: self.message,
            })
    }
}

pub(crate) fn peel(mut expr: ast::Expr) -> Option<ast::Expr> {
    while let ast::Expr::ParenExpr(paren) = expr {
        expr = paren.expr()?;
    }
    Some(expr)
}

pub(crate) fn method(expr: ast::Expr, names: &[&str], arity: usize) -> Option<ast::MethodCallExpr> {
    let ast::Expr::MethodCallExpr(call) = peel(expr)? else {
        return None;
    };
    let name = call.name_ref()?;
    (names.contains(&name.text()) && call.arg_list()?.args().count() == arity).then_some(call)
}

pub(crate) fn one_argument(call: &impl HasArgList) -> Option<ast::Expr> {
    let mut args = call.arg_list()?.args();
    let argument = args.next()?;
    args.next().is_none().then_some(argument)
}

pub(crate) fn fact(node: &impl AstNode, fact: StringFact) -> Requirement {
    Requirement::Fact(node.syntax().text_range(), fact)
}

pub(crate) fn variant(node: &impl AstNode, variant: StandardVariant) -> Requirement {
    Requirement::StandardVariant(node.syntax().text_range(), variant)
}

pub(crate) fn range(node: &impl AstNode) -> TextRange {
    crate::code_range(node.syntax())
}

/// Narrow dispatch inside the scanner's existing traversal.
#[must_use]
pub fn lower(node: &SyntaxNode) -> [Option<Site>; 2] {
    if let Some(call) = ast::MethodCallExpr::cast(node.clone()) {
        let Some(name) = call.name_ref() else {
            return [None, None];
        };
        return match name.text() {
            "splitn" | "rsplitn" | "splitn_mut" | "rsplitn_mut" => {
                [crate::suspicious_splitn::lower(node), None]
            },
            "next" => [
                crate::manual_split_once::lower(node),
                crate::needless_splitn::lower(node),
            ],
            "nth" => [
                crate::manual_split_once::lower(node),
                crate::needless_splitn::lower(node),
            ],
            "contains" => [crate::manual_is_ascii_check::lower(node), None],
            "replace" => [crate::collapsible_str_replace::lower(node), None],
            "as_bytes" => [
                crate::redundant_as_str::lower(&call),
                crate::sliced_string_as_bytes::lower(&call),
            ],
            "is_empty" => [
                crate::needless_as_bytes::lower(&call),
                crate::redundant_as_str::lower(&call),
            ],
            "len" => [crate::needless_as_bytes::lower(&call), None],
            "push_str" | "insert_str" => [crate::single_char_add_str::lower(&call), None],
            "extend" => [crate::string_extend_chars::lower(&call), None],
            "split_whitespace" => [crate::trim_split_whitespace::lower(&call), None],
            "repeat" => [crate::repeat_once::lower(&call), None],
            "collect" => [crate::manual_str_repeat::lower(&call), None],
            _ => [None, None],
        };
    }
    if ast::MatchExpr::can_cast(node.kind()) {
        return [crate::match_str_case_mismatch::lower(node), None];
    }
    if ast::BinExpr::can_cast(node.kind()) {
        return [
            crate::manual_ignore_case_cmp::lower(node),
            crate::chars_next_cmp::lower(node).or_else(|| crate::chars_last_cmp::lower(node)),
        ];
    }
    [
        ast::CallExpr::cast(node.clone())
            .and_then(|call| crate::string_from_utf8_as_bytes::lower(&call)),
        None,
    ]
}

#[cfg(test)]
pub(crate) fn reports(expression: &str, lint: &Lint<'_>) -> bool {
    let text = format!("fn probe() {{ let _ = {expression}; }}");
    let parsed = ra_ap_syntax::SourceFile::parse(&text, ra_ap_syntax::Edition::CURRENT);
    parsed.tree().syntax().descendants().any(|node| {
        lower(&node)
            .into_iter()
            .flatten()
            .any(|site| site.lint.name == lint.name)
    })
}
