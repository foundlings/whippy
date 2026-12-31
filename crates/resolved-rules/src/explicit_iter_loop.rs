use whippy_levels::{Level, Lint};

pub static LINT: Lint<'static> = Lint {
    name: "clippy::explicit_iter_loop",
    groups: &["clippy::all", "clippy::default", "clippy::style"],
    default: Level::Warn,
};

use crate::written_msrv::{Msrv, inherited, parse};
use ra_ap_syntax::{
    ast::{self, HasArgList},
    AstNode, TextRange,
};
use whippy_candidate::Candidate;
use whippy_evidence::{Ask, Facts, IteratorCheck, Want};

pub struct Site {
    pub range: TextRange,
    written: Msrv,
}

impl Site {
    #[must_use]
    pub fn lower(expression: ast::ForExpr) -> Option<Self> {
        let ast::Expr::MethodCallExpr(call) = crate::extraction::ungroup(expression.iterable()?)?
        else {
            return None;
        };
        let name = call.name_ref()?;
        if !matches!(name.text(), "iter" | "iter_mut") || call.arg_list()?.args().next().is_some() {
            return None;
        }
        Some(Self {
            range: call.syntax().text_range(),
            written: inherited(call.syntax())?,
        })
    }

    #[must_use]
    pub fn question(&self, configured: Option<&str>, manifest: Option<(u64, u64)>) -> Ask {
        let allow_long_arrays = match self.written {
            Msrv::Explicit(major, minor) => (major, minor) >= (1, 47),
            Msrv::Unspecified => match configured {
                Some(value) => parse(value).is_some_and(|version| version >= (1, 47)),
                None => manifest.is_none_or(|version| version >= (1, 47)),
            },
        };
        crate::ask(
            self.range,
            Want::IteratorCheck(IteratorCheck::ExplicitIterLoop { allow_long_arrays }),
        )
    }

    #[must_use]
    pub fn check(
        &self,
        facts: &Facts,
        configured: Option<&str>,
        manifest: Option<(u64, u64)>,
    ) -> Option<Candidate> {
        let ask = self.question(configured, manifest);
        facts.holds(ask.span, ask.want).then_some(Candidate {
            lint: &LINT,
            range: self.range,
            message: "it is more concise to loop over references to containers instead of using explicit iteration methods",
        })
    }
}

#[cfg(test)]
#[path = "tests/explicit_iter_loop.rs"]
mod tests;
