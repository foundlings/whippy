//! Evidence requests and source spans shared by the pointer checks.
use ra_ap_syntax::{AstNode, SyntaxNode, TextRange, ast};
use whippy_candidate::Candidate;
use whippy_evidence::{Ask, Facts, PointerCheck, Want};
use whippy_levels::Lint;

#[derive(Clone, Copy)]
pub struct Site {
    pub range: TextRange,
    pub lint: &'static Lint<'static>,
    check: PointerCheck,
    question: TextRange,
    group: Option<TextRange>,
    message: &'static str,
}

impl Site {
    pub(crate) fn new(
        node: &SyntaxNode,
        report: &SyntaxNode,
        check: PointerCheck,
        lint: &'static Lint<'static>,
        message: &'static str,
    ) -> Self {
        Self::from_ranges(
            node.text_range(),
            crate::code_range(report),
            check,
            lint,
            message,
        )
    }

    pub(crate) fn from_ranges(
        question: TextRange,
        range: TextRange,
        check: PointerCheck,
        lint: &'static Lint<'static>,
        message: &'static str,
    ) -> Self {
        Self {
            range,
            lint,
            check,
            question,
            group: None,
            message,
        }
    }

    pub(crate) fn from_group_ranges(
        question: TextRange,
        range: TextRange,
        group: TextRange,
        check: PointerCheck,
        lint: &'static Lint<'static>,
        message: &'static str,
    ) -> Self {
        Self {
            range,
            lint,
            check,
            question,
            group: Some(group),
            message,
        }
    }

    #[must_use]
    pub fn question(self) -> Ask {
        crate::ask(self.question, Want::PointerCheck(self.check))
    }

    #[must_use]
    pub fn group(self) -> Option<TextRange> {
        self.group
    }

    #[must_use]
    pub fn matches(self, facts: &Facts) -> bool {
        let question = self.question();
        facts.holds(question.span, question.want)
    }

    #[must_use]
    pub fn finding(self, facts: &Facts) -> Option<Candidate> {
        self.matches(facts).then_some(Candidate {
            lint: self.lint,
            range: self.range,
            message: self.message,
        })
    }
}

pub(crate) fn ungroup(mut value: ast::Expr) -> Option<ast::Expr> {
    while let ast::Expr::ParenExpr(paren) = value {
        value = paren.expr()?;
    }
    Some(value)
}

pub(crate) fn call_name(call: &ast::CallExpr) -> Option<ast::NameRef> {
    let ast::Expr::PathExpr(path) = ungroup(call.expr()?)? else {
        return None;
    };
    path.path()?.segment()?.name_ref()
}

pub(crate) fn comparison(node: &SyntaxNode) -> Option<[ast::Expr; 2]> {
    let binary = ast::BinExpr::cast(node.clone())?;
    if !matches!(
        binary.op_kind()?,
        ast::BinaryOp::CmpOp(ast::CmpOp::Eq { .. })
    ) {
        return None;
    }
    Some([ungroup(binary.lhs()?)?, ungroup(binary.rhs()?)?])
}

pub(crate) fn slice_constructor(call: &ast::CallExpr) -> bool {
    call_name(call)
        .is_some_and(|name| matches!(name.text(), "from_raw_parts" | "from_raw_parts_mut"))
}
