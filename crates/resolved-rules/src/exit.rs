//! Direct fully qualified calls to the standard process exit function.
use ra_ap_syntax::{
    AstNode, SyntaxNode, TextRange,
    ast::{self, HasArgList, HasName},
};
use whippy_candidate::Candidate;
use whippy_evidence::{Ask, Facts, Span, StandardItem, Want};
use whippy_levels::{Level, Lint};

pub static LINT: Lint<'static> = Lint {
    name: "clippy::exit",
    groups: &["clippy::restriction"],
    default: Level::Allow,
};

pub struct Site {
    range: TextRange,
    definition: Ask,
}

impl Site {
    #[must_use]
    pub fn lower(node: &SyntaxNode) -> Option<Self> {
        let call = ast::CallExpr::cast(node.clone())?;
        if call.arg_list()?.args().count() != 1 {
            return None;
        }
        let ast::Expr::PathExpr(callee) = call.expr()? else {
            return None;
        };
        let written = callee.path()?.syntax().text().to_string();
        if !matches!(
            written.as_str(),
            "std::process::exit" | "::std::process::exit"
        ) {
            return None;
        }
        let owner = call.syntax().ancestors().find_map(ast::Item::cast)?;
        let ast::Item::Fn(function) = owner else {
            return None;
        };
        if function.name()?.text() == "main"
            || ast::AssocItemList::can_cast(function.syntax().parent()?.kind())
        {
            return None;
        }
        let range = call.syntax().text_range();
        Some(Self {
            range,
            definition: Ask {
                span: Span {
                    start: u32::from(range.start()),
                    end: u32::from(range.end()),
                },
                want: Want::StandardItem(StandardItem::ProcessExit),
            },
        })
    }

    #[must_use]
    pub fn target(&self) -> (TextRange, &'static Lint<'static>) {
        (self.range, &LINT)
    }

    pub fn questions(&self) -> impl Iterator<Item = Ask> {
        [self.definition].into_iter()
    }

    #[must_use]
    pub fn check(&self, facts: &Facts) -> Option<Candidate> {
        facts
            .holds(self.definition.span, self.definition.want)
            .then_some(Candidate {
                lint: &LINT,
                range: self.range,
                message: "usage of `process::exit`",
            })
    }
}

#[cfg(test)]
#[path = "tests/exit.rs"]
mod tests;
