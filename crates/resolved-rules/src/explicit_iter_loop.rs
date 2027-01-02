use whippy_levels::{Level, Lint};

pub static LINT: Lint<'static> = Lint {
    name: "clippy::explicit_iter_loop",
    groups: &["clippy::pedantic"],
    default: Level::Allow,
};

use crate::written_msrv::{Msrv, inherited, parse};
use ra_ap_syntax::{
    ast::{self, HasArgList},
    AstNode, TextRange,
};
use whippy_candidate::Candidate;
use whippy_evidence::{Answer, ReceiverAdjustment, Ask, Facts, IteratorCheck, Want};

pub struct Site {
    pub range: TextRange,
    written: Msrv,
    receiver: Option<String>,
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
            receiver: match call.receiver()? {
                ast::Expr::PathExpr(path)
                    if !call
                        .syntax()
                        .descendants_with_tokens()
                        .any(|part| part.kind() == ra_ap_syntax::SyntaxKind::COMMENT) =>
                {
                    Some(path.syntax().text().to_string())
                },
                _ => None,
            },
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
    ) -> Option<(Candidate, Option<crate::SourceEdit>)> {
        let ask = self.question(configured, manifest);
        let edit = match facts.answer(ask.span, ask.want)? {
            Answer::Holds(true) => None,
            Answer::ReceiverAdjustment(Some(adjustment)) => {
                let prefix = match adjustment {
                    ReceiverAdjustment::None => "",
                    ReceiverAdjustment::Borrow => "&",
                    ReceiverAdjustment::BorrowMut => "&mut ",
                    ReceiverAdjustment::Reborrow | ReceiverAdjustment::ReborrowMut => return None,
                };
                self.receiver.as_ref().map(|name| crate::SourceEdit {
                    range: self.range,
                    replacement: format!("{prefix}{name}"),
                })
            },
            _ => return None,
        };
        Some((
            Candidate {
                lint: &LINT,
                range: self.range,
                message: "it is more concise to loop over references to containers instead of using explicit iteration methods",
            },
            edit,
        ))
    }
}

#[cfg(test)]
#[path = "tests/explicit_iter_loop.rs"]
mod tests;
