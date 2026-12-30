//! Evidence requests and source spans shared by the pointer checks.
use crate::written_msrv::{self, Msrv};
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
    minimum: Option<Minimum>,
    competing_lint: Option<&'static Lint<'static>>,
}

#[derive(Clone, Copy)]
struct Minimum {
    required: (u32, u32),
    before: Option<(u32, u32)>,
    written: Msrv,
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
            minimum: None,
            competing_lint: None,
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
            minimum: None,
            competing_lint: None,
        }
    }

    pub(crate) fn with_competing_lint(mut self, lint: &'static Lint<'static>) -> Self {
        self.competing_lint = Some(lint);
        self
    }

    #[must_use]
    pub fn competing_lint(self) -> Option<&'static Lint<'static>> {
        self.competing_lint
    }

    pub(crate) fn with_minimum(mut self, node: &SyntaxNode, required: (u32, u32)) -> Option<Self> {
        let written = written_msrv::inherited(node)?;
        self.minimum = Some(Minimum {
            required,
            before: None,
            written,
        });
        Some(self)
    }

    pub(crate) fn with_versions(
        mut self,
        node: &SyntaxNode,
        required: (u32, u32),
        before: (u32, u32),
    ) -> Option<Self> {
        let written = written_msrv::inherited(node)?;
        self.minimum = Some(Minimum {
            required,
            before: Some(before),
            written,
        });
        Some(self)
    }

    #[must_use]
    pub(crate) fn supports(
        mut self,
        required: (u32, u32),
        configured: Option<&str>,
        manifest: Option<(u64, u64)>,
    ) -> bool {
        let Some(minimum) = self.minimum.as_mut() else {
            return false;
        };
        minimum.required = required;
        self.available(configured, manifest)
    }

    #[must_use]
    pub fn available(self, configured: Option<&str>, manifest: Option<(u64, u64)>) -> bool {
        let Some(Minimum {
            required,
            before,
            written,
        }) = self.minimum
        else {
            return true;
        };
        let version = match written {
            Msrv::Explicit(major, minor) => Some((u64::from(major), u64::from(minor))),
            Msrv::Unspecified => match configured {
                Some(value) => {
                    let Some((major, minor)) = written_msrv::parse(value) else {
                        return false;
                    };
                    Some((u64::from(major), u64::from(minor)))
                },
                None => manifest,
            },
        };
        version.map_or(before.is_none(), |version| {
            version >= (u64::from(required.0), u64::from(required.1))
                && before
                    .is_none_or(|(major, minor)| version < (u64::from(major), u64::from(minor)))
        })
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

#[expect(
    clippy::wildcard_enum_match_arm,
    reason = "Only known written place expressions qualify"
)]
pub(crate) fn is_written_place(operand: ast::Expr) -> bool {
    match operand {
        ast::Expr::PathExpr(_) => true,
        ast::Expr::FieldExpr(field) => field.expr().and_then(ungroup).is_some_and(is_written_place),
        ast::Expr::IndexExpr(index) => index.base().and_then(ungroup).is_some_and(is_written_place),
        ast::Expr::PrefixExpr(prefix) => {
            prefix.op_kind() == Some(ast::UnaryOp::Deref)
                && prefix
                    .expr()
                    .and_then(ungroup)
                    .is_some_and(is_written_place)
        },
        _ => false,
    }
}
