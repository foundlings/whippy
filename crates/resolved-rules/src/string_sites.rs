//! Small shared syntax and evidence helpers for string call rules.
use ra_ap_syntax::{
    AstNode, SyntaxNode, TextRange,
    ast::{self, HasArgList},
};
use whippy_candidate::Candidate;
use whippy_evidence::{Answer, Ask, Constant, Definition, Facts, Owner, StandardItem, StringFact, Want};
use whippy_levels::Lint;

pub struct Site {
    pub lint: &'static Lint<'static>,
    pub range: TextRange,
    message: Message,
    requirements: Vec<Requirement>,
    maybe_incorrect_edits: Vec<crate::SourceEdit>,
    machine_edits: Vec<crate::SourceEdit>,
}

#[derive(Clone, Copy)]
pub(crate) enum Message {
    Static(&'static str),
    IntegerChoice {
        range: TextRange,
        zero: &'static str,
        one: &'static str,
    },
}

impl Message {
    fn resolve(self, facts: &Facts) -> Option<&'static str> {
        match self {
            Self::Static(message) => Some(message),
            Self::IntegerChoice { range, zero, one } => {
                match facts.answer(crate::span(range), Want::DirectConstant) {
                    Some(Answer::Constant(Constant::Integer(0))) => Some(zero),
                    Some(Answer::Constant(Constant::Integer(1))) => Some(one),
                    _ => None,
                }
            },
        }
    }
}

#[derive(Clone, Copy)]
pub(crate) enum Requirement {
    Fact(TextRange, StringFact),
    MacroOperand(TextRange, whippy_evidence::MacroOperand),
    SameLocal(TextRange, TextRange),
    ConstantOne(TextRange),
    StandardItem(TextRange, StandardItem),
    BuiltinPrimitiveMethod(TextRange, &'static str),
}

impl Requirement {
    fn question(self) -> Ask {
        match self {
            Self::Fact(range, fact) => crate::ask(range, Want::StringFact(fact)),
            Self::MacroOperand(range, operand) => crate::ask(range, Want::MacroOperand(operand)),
            Self::SameLocal(left, right) => crate::ask(left, Want::SameLocal(crate::span(right))),
            Self::ConstantOne(range) => crate::ask(range, Want::DirectConstant),
            Self::StandardItem(range, item) => crate::ask(range, Want::StandardItem(item)),
            Self::BuiltinPrimitiveMethod(range, _) => crate::ask(range, Want::Definition),
        }
    }

    fn holds(self, facts: &Facts) -> bool {
        let question = self.question();
        match self {
            Self::Fact(..) => facts.holds(question.span, question.want),
            Self::MacroOperand(..) => matches!(
                facts.answer(question.span, question.want),
                Some(Answer::Holds(true))
            ),
            Self::SameLocal(..) => facts.holds(question.span, question.want),
            Self::ConstantOne(_) => matches!(
                facts.answer(question.span, question.want),
                Some(Answer::Constant(Constant::Integer(1)))
            ),
            Self::StandardItem(_, _) => matches!(
                facts.answer(question.span, question.want),
                Some(Answer::Holds(true))
            ),
            Self::BuiltinPrimitiveMethod(_, expected) => matches!(
                facts.definition(question.span),
                Some(Definition::Method { owner: Owner::NonAdt, name }) if name == expected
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
        Self::with_message(lint, range, Message::Static(message), requirements)
    }

    pub(crate) fn with_message(
        lint: &'static Lint<'static>,
        range: TextRange,
        message: Message,
        requirements: impl IntoIterator<Item = Requirement>,
    ) -> Self {
        Self {
            lint,
            range,
            message,
            requirements: requirements.into_iter().collect(),
            maybe_incorrect_edits: Vec::new(),
            machine_edits: Vec::new(),
        }
    }

    pub(crate) fn with_maybe_incorrect_edit(
        mut self,
        range: TextRange,
        replacement: impl Into<String>,
    ) -> Self {
        self.maybe_incorrect_edits.push(crate::SourceEdit {
            range,
            replacement: replacement.into(),
        });
        self
    }

    pub fn maybe_incorrect_edits(&self) -> Option<&[crate::SourceEdit]> {
        (!self.maybe_incorrect_edits.is_empty()).then_some(&self.maybe_incorrect_edits)
    }

    pub(crate) fn with_machine_edit(
        mut self,
        range: TextRange,
        replacement: impl Into<String>,
    ) -> Self {
        self.machine_edits.push(crate::SourceEdit {
            range,
            replacement: replacement.into(),
        });
        self
    }

    pub fn machine_edits(&self) -> Option<&[crate::SourceEdit]> {
        (!self.machine_edits.is_empty()).then_some(&self.machine_edits)
    }

    pub fn questions(&self) -> impl Iterator<Item = Ask> + '_ {
        let count = match self.message {
            Message::Static(_) => None,
            Message::IntegerChoice { range, .. } => Some(crate::ask(range, Want::DirectConstant)),
        };
        self.requirements
            .iter()
            .copied()
            .map(Requirement::question)
            .chain(count)
    }

    #[must_use]
    pub fn check(&self, facts: &Facts) -> Option<Candidate> {
        self.requirements
            .iter()
            .all(|requirement| requirement.holds(facts))
            .then_some(())?;
        Some(Candidate {
            lint: self.lint,
            range: self.range,
            message: self.message.resolve(facts)?,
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

pub(crate) fn item(node: &impl AstNode, item: StandardItem) -> Requirement {
    Requirement::StandardItem(node.syntax().text_range(), item)
}

pub(crate) fn primitive_method(node: &impl AstNode, name: &'static str) -> Requirement {
    Requirement::BuiltinPrimitiveMethod(node.syntax().text_range(), name)
}

pub(crate) fn range(node: &impl AstNode) -> TextRange {
    crate::code_range(node.syntax())
}

/// Narrow dispatch inside the scanner's existing traversal.
#[must_use]
pub fn lower(node: &SyntaxNode) -> Vec<Option<Site>> {
    if let Some(call) = ast::MacroCall::cast(node.clone()) {
        return crate::needless_as_bytes::lower_macro(&call);
    }
    if ast::ForExpr::can_cast(node.kind()) {
        return crate::char_indices_as_byte_indices::lower(node)
            .into_iter()
            .map(Some)
            .collect();
    }
    if let Some(call) = ast::MethodCallExpr::cast(node.clone()) {
        let Some(name) = call.name_ref() else {
            return vec![None];
        };
        let mut sites = match name.text() {
            "to_owned" | "to_string" | "into" | "unwrap" | "expect" => {
                vec![crate::manual_string_new::lower(node)]
            },
            "is_some" => vec![crate::to_digit_is_some::lower(&call)],
            "is_digit" => vec![crate::is_digit_ascii_radix::lower(&call)],
            "count" => vec![crate::bytes_count_to_len::lower(&call)],
            "all" | "any" => vec![crate::needless_character_iteration::lower(&call)],
            "nth" => vec![
                crate::bytes_nth::lower(&call),
                crate::manual_split_once::lower(node),
                crate::needless_splitn::lower(node),
            ],
            "find" | "split" | "splitn" | "rsplit" | "rsplitn" | "trim_matches"
            | "trim_start_matches" | "trim_end_matches" => vec![
                crate::str_split_at_newline::lower(&call),
                crate::manual_pattern_char_comparison::lower(&call),
                crate::suspicious_splitn::lower(node),
            ],
            "starts_with" | "ends_with" => vec![crate::manual_strip::lower(&call)],
            "replace" => vec![
                crate::no_effect_replace::lower(&call),
                crate::collapsible_str_replace::lower(call.syntax()),
            ],
            "replacen" => vec![crate::no_effect_replace::lower(&call), None],
            "splitn_mut" | "rsplitn_mut" => {
                vec![crate::suspicious_splitn::lower(node), None]
            },
            "next" => [
                crate::manual_split_once::lower(node),
                crate::needless_splitn::lower(node),
            ]
            .into(),
            "as_bytes" => vec![
                crate::redundant_as_str::lower(&call),
                crate::sliced_string_as_bytes::lower(&call),
            ],
            "is_empty" => vec![
                crate::needless_as_bytes::lower(&call),
                crate::redundant_as_str::lower(&call),
            ],
            "len" => vec![crate::needless_as_bytes::lower(&call), None],
            "push_str" => vec![
                crate::single_char_add_str::lower(&call),
                crate::format_push_string::lower(node),
            ],
            "insert_str" => vec![crate::single_char_add_str::lower(&call), None],
            "extend" => vec![crate::string_extend_chars::lower(&call), None],
            "split_whitespace" => vec![crate::trim_split_whitespace::lower(&call), None],
            "repeat" => vec![crate::repeat_once::lower(&call), None],
            "collect" => vec![crate::manual_str_repeat::lower(&call), None],
            _ => vec![None, None],
        };
        if let Some(site) = crate::single_char_pattern::lower(&call, name.text()) {
            sites.push(Some(site));
        }
        return sites;
    }
    if ast::MatchExpr::can_cast(node.kind()) {
        return vec![crate::match_str_case_mismatch::lower(node), None];
    }
    if ast::BinExpr::can_cast(node.kind()) {
        return vec![
            crate::format_push_string::lower(node),
            crate::chars_next_cmp::lower(node).or_else(|| crate::chars_last_cmp::lower(node)),
        ];
    }
    vec![
        ast::CallExpr::cast(node.clone())
            .and_then(|call| crate::string_from_utf8_as_bytes::lower(&call)),
        crate::manual_string_new::lower(node),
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
