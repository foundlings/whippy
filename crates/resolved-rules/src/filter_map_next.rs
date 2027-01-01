use ra_ap_syntax::{AstNode, TextRange, ast, ast::HasArgList};
use whippy_candidate::Candidate;
use whippy_evidence::{Ask, Facts, StandardItem, Want};
use whippy_levels::{Level, Lint};

pub static LINT: Lint<'static> = Lint {
    name: "clippy::filter_map_next",
    groups: &["clippy::pedantic"],
    default: Level::Allow,
};

const MESSAGE: &str = "called `filter_map(..).next()` on an `Iterator`";

pub struct Site {
    pub range: TextRange,
    pub edit: crate::SourceEdit,
    filter_map: TextRange,
    msrv: crate::written_msrv::Msrv,
    pub review: bool,
}

impl Site {
    #[must_use]
    pub fn lower(call: &ast::MethodCallExpr) -> Option<Self> {
        if call.name_ref()?.text() != "next" || call.arg_list()?.args().next().is_some() {
            return None;
        }
        let ast::Expr::MethodCallExpr(filter_map) = call.receiver()? else {
            return None;
        };
        if filter_map.name_ref()?.text() != "filter_map" {
            return None;
        }
        let mut arguments = filter_map.arg_list()?.args();
        let argument = arguments.next()?;
        if arguments.next().is_some() {
            return None;
        }
        let receiver = filter_map.receiver()?;
        Some(Self {
            range: crate::code_range(call.syntax()),
            filter_map: crate::code_range(filter_map.syntax()),
            msrv: crate::written_msrv::inherited(call.syntax())?,
            review: matches!(receiver, ast::Expr::ParenExpr(_)),
            edit: crate::SourceEdit {
                range: crate::code_range(call.syntax()),
                replacement: format!(
                    "{}.find_map({})",
                    receiver.syntax().text(),
                    argument.syntax().text()
                ),
            },
        })
    }

    #[must_use]
    pub fn asks(&self) -> Vec<Ask> {
        vec![
            crate::ask(
                self.filter_map,
                Want::StandardItem(StandardItem::IteratorMethod),
            ),
            crate::ask(self.range, Want::StandardItem(StandardItem::IteratorMethod)),
        ]
    }

    #[must_use]
    pub fn check(&self, facts: &Facts) -> Option<Candidate> {
        self.asks()
            .into_iter()
            .all(|ask| facts.holds(ask.span, ask.want))
            .then_some(Candidate {
                lint: &LINT,
                range: self.range,
                message: MESSAGE,
            })
    }

    #[must_use]
    pub fn supports_msrv(&self, configured: Option<&str>, manifest: Option<(u64, u64)>) -> bool {
        if let crate::written_msrv::Msrv::Explicit(major, minor) = self.msrv {
            return (major, minor) >= (1, 30);
        }
        match configured {
            Some(text) => {
                crate::written_msrv::parse(text).is_some_and(|version| version >= (1, 30))
            },
            None => manifest.is_none_or(|version| version >= (1, 30)),
        }
    }
}
