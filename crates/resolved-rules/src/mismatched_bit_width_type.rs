use ra_ap_syntax::{AstNode, SyntaxNode, TextRange, ast, ast::HasArgList};
use whippy_candidate::Candidate;
use whippy_evidence::{Answer, Ask, Facts, Want};
use crate::written_msrv::{self, Msrv};
use whippy_levels::{Level, Lint};

pub static LINT: Lint<'static> = Lint {
    name: "clippy::mismatched_bit_width_type",
    groups: &["clippy::suspicious", "clippy::default", "clippy::all"],
    default: Level::Warn,
};

#[derive(Clone, Copy)]
pub struct Site {
    pub range: TextRange,
    msrv: Msrv,
}

impl Site {
    #[must_use]
    pub fn lower(node: &SyntaxNode) -> Option<Self> {
        let binary = ast::BinExpr::cast(node.clone())?;
        if binary.op_kind()? != ast::BinaryOp::ArithOp(ast::ArithOp::Sub) {
            return None;
        }
        let left = binary.lhs()?;
        let ast::Expr::PathExpr(path_expression) = left else {
            return None;
        };
        let path = path_expression.path()?;
        if path.segment()?.name_ref()?.text() != "BITS" {
            return None;
        }
        path.qualifier()?;
        let right = binary.rhs()?;
        let ast::Expr::MethodCallExpr(method) = right else {
            return None;
        };
        if method.name_ref()?.text() != "leading_zeros"
            || method.arg_list()?.args().next().is_some()
        {
            return None;
        }
        if node
            .descendants()
            .any(|child| ast::MacroCall::can_cast(child.kind()))
        {
            return None;
        }
        Some(Self {
            range: node.text_range(),
            msrv: written_msrv::inherited(node)?,
        })
    }

    #[must_use]
    pub fn question(self, configured: Option<&str>, manifest: Option<(u64, u64)>) -> Option<Ask> {
        self.question_for(configured, manifest, Want::MismatchedBitWidth)
    }

    #[must_use]
    pub fn manual_question(
        self,
        configured: Option<&str>,
        manifest: Option<(u64, u64)>,
    ) -> Option<Ask> {
        self.question_for(configured, manifest, Want::ManualBitWidth)
    }

    fn question_for(
        self,
        configured: Option<&str>,
        manifest: Option<(u64, u64)>,
        want: Want,
    ) -> Option<Ask> {
        const MINIMUM: (u32, u32) = (1, 97);
        let supports = match self.msrv {
            Msrv::Explicit(major, minor) => (major, minor) >= MINIMUM,
            Msrv::Unspecified => match configured {
                Some(version) => written_msrv::parse(version).is_some_and(|v| v >= MINIMUM),
                None => manifest.is_none_or(|(major, minor)| (major, minor) >= (1, 97)),
            },
        };
        supports.then(|| crate::ask(self.range, want))
    }

    #[must_use]
    pub fn check(
        self,
        facts: &Facts,
        configured: Option<&str>,
        manifest: Option<(u64, u64)>,
    ) -> Option<Candidate> {
        let ask = self.question(configured, manifest)?;
        matches!(facts.answer(ask.span, ask.want), Some(Answer::Holds(true))).then_some(Candidate {
            lint: &LINT,
            range: self.range,
            message: "possible buggy implementation of `bit_width`",
        })
    }
}

#[cfg(test)]
#[path = "tests/mismatched_bit_width_type.rs"]
mod tests;
