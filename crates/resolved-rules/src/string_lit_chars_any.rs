use ra_ap_syntax::{
    AstNode, TextRange,
    ast::{self, BinaryOp, HasArgList, HasName},
};
use whippy_candidate::Candidate;
use whippy_evidence::{Ask, Facts, StandardItem, Want};
use whippy_levels::{Level, Lint};

pub static LINT: Lint<'static> = Lint {
    name: "clippy::string_lit_chars_any",
    groups: &["clippy::restriction"],
    default: Level::Allow,
};

pub struct Site {
    pub range: TextRange,
    pub edit: crate::SourceEdit,
    any: TextRange,
    scrutinee: TextRange,
    msrv: crate::written_msrv::Msrv,
}

impl Site {
    #[must_use]
    pub fn lower(call: &ast::MethodCallExpr) -> Option<Self> {
        if call.name_ref()?.text() != "any" || call.arg_list()?.args().count() != 1 {
            return None;
        }
        let ast::Expr::MethodCallExpr(chars) = crate::extraction::ungroup(call.receiver()?)? else {
            return None;
        };
        if chars.name_ref()?.text() != "chars" || chars.arg_list()?.args().next().is_some() {
            return None;
        }
        let ast::Expr::Literal(literal) = crate::extraction::ungroup(chars.receiver()?)? else {
            return None;
        };
        let ast::LiteralKind::String(string) = literal.kind() else {
            return None;
        };
        let value = string.value().ok()?;
        if value.is_empty() {
            return None;
        }

        let ast::Expr::ClosureExpr(closure) =
            crate::extraction::ungroup(call.arg_list()?.args().next()?)?
        else {
            return None;
        };
        let mut parameters = closure.param_list()?.params();
        let ast::Pat::IdentPat(binding) = parameters.next()?.pat()? else {
            return None;
        };
        if parameters.next().is_some()
            || binding.mut_token().is_some()
            || binding.ref_token().is_some()
            || binding.pat().is_some()
        {
            return None;
        }
        let binding_name = binding.name()?;
        let body = crate::extraction::ungroup(closure.body()?)?;
        let body = match body {
            ast::Expr::BlockExpr(block) => {
                if block.statements().next().is_some() {
                    return None;
                }
                crate::extraction::ungroup(block.tail_expr()?)?
            },
            expression => expression,
        };
        let ast::Expr::BinExpr(comparison) = body else {
            return None;
        };
        if comparison.op_kind()? != BinaryOp::CmpOp(ast::CmpOp::Eq { negated: false }) {
            return None;
        }
        let left = crate::extraction::ungroup(comparison.lhs()?)?;
        let right = crate::extraction::ungroup(comparison.rhs()?)?;
        let (scrutinee, peer) = match (
            is_binding(&left, binding_name.text()),
            is_binding(&right, binding_name.text()),
        ) {
            (true, false) => (right, left),
            (false, true) => (left, right),
            _ => return None,
        };
        if !matches!(peer, ast::Expr::PathExpr(_)) {
            return None;
        }
        let scrutinee_range = scrutinee.syntax().text_range();
        let replacement = format!(
            "matches!({}, {})",
            scrutinee.syntax().text(),
            value
                .chars()
                .map(|character| format!("{character:?}"))
                .collect::<Vec<_>>()
                .join(" | ")
        );
        Some(Self {
            range: crate::code_range(call.syntax()),
            edit: crate::SourceEdit {
                range: crate::code_range(call.syntax()),
                replacement,
            },
            any: call.syntax().text_range(),
            scrutinee: scrutinee_range,
            msrv: crate::written_msrv::inherited(call.syntax())?,
        })
    }

    /// Apply the effective MSRV for the `matches!` macro.
    #[must_use]
    pub fn supports_msrv(&self, configured: Option<&str>, manifest: Option<(u64, u64)>) -> bool {
        match self.msrv {
            crate::written_msrv::Msrv::Explicit(major, minor) => (major, minor) >= (1, 42),
            crate::written_msrv::Msrv::Unspecified => match configured {
                Some(text) => {
                    crate::written_msrv::parse(text).is_some_and(|version| version >= (1, 42))
                },
                None => manifest.is_none_or(|version| version >= (1, 42)),
            },
        }
    }

    #[must_use]
    pub fn asks(&self) -> Vec<Ask> {
        vec![
            crate::ask(self.any, Want::StandardItem(StandardItem::IteratorMethod)),
            crate::ask(self.scrutinee, Want::SameLocal(crate::span(self.scrutinee))),
        ]
    }

    #[must_use]
    pub fn check(&self, facts: &Facts) -> Option<Candidate> {
        if self
            .asks()
            .into_iter()
            .any(|ask| !facts.holds(ask.span, ask.want))
        {
            return None;
        }
        Some(Candidate {
            lint: &LINT,
            range: self.range,
            message: "usage of `.chars().any(...)` to check if a char matches any from a string literal",
        })
    }
}

fn is_binding(expression: &ast::Expr, name: &str) -> bool {
    matches!(expression, ast::Expr::PathExpr(path)
        if path.path().is_some_and(|path| path.as_single_name_ref().is_some_and(|binding| binding.text() == name)))
}
