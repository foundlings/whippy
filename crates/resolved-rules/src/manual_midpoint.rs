use ra_ap_syntax::{AstNode, TextRange, ast::{self, ArithOp, BinaryOp, Expr}};
use whippy_candidate::Candidate;
use whippy_evidence::{Ask, Facts, Type, Want};
use whippy_levels::{Level, Lint};

use crate::{operator_site::location, operator_value::strip};

pub static LINT: Lint<'static> = Lint {
    name: "clippy::manual_midpoint",
    groups: &["clippy::all", "clippy::default", "clippy::complexity"],
    default: Level::Warn,
};

pub struct Site {
    pub range: TextRange,
    left: TextRange,
    right: TextRange,
    left_text: String,
    right_text: String,
    msrv: crate::written_msrv::Msrv,
}

impl Site {
    #[must_use]
    pub fn lower(_binary: &ast::BinExpr) -> Option<Self> {
        None
    }

    #[must_use]
    pub fn supports_msrv(&self, configured: Option<&str>, manifest: Option<(u64, u64)>) -> bool {
        let minimum = match self.type_name_placeholder() {
            Some(name) if name.starts_with('i') => (1, 87),
            Some(_) => (1, 85),
            None => return false,
        };
        match self.msrv {
            crate::written_msrv::Msrv::Explicit(major, minor) => (major, minor) >= minimum,
            crate::written_msrv::Msrv::Unspecified => match configured {
                Some(text) => crate::written_msrv::parse(text).is_some_and(|v| v >= minimum),
                None => manifest.is_none_or(|v| v >= minimum),
            },
        }
    }

    fn type_name_placeholder(&self) -> Option<&str> { None }

    #[must_use]
    pub fn asks(&self) -> Vec<Ask> {
        vec![crate::ask(self.left, Want::Type), crate::ask(self.right, Want::Type)]
    }

    #[must_use]
    pub fn check(&self, _facts: &Facts) -> Option<Candidate> {
        None
    }

    pub fn edit(&self, _facts: &Facts) -> Option<crate::SourceEdit> {
        None
    }
}

#[cfg(test)]
#[path = "tests/manual_midpoint.rs"]
mod tests;
