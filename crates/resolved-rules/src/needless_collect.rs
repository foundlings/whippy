use ra_ap_syntax::{AstNode, TextRange, ast, ast::HasGenericArgs};
use whippy_candidate::Candidate;
use whippy_evidence::{Ask, Facts, NeedlessCollect, Want};
use whippy_levels::{Level, Lint};

pub static LINT: Lint<'static> = Lint {
    name: "clippy::needless_collect",
    groups: &["clippy::all", "clippy::default", "clippy::nursery"],
    default: Level::Warn,
};

#[derive(Clone, Copy)]
pub struct Site {
    pub range: TextRange,
    collect: TextRange,
    kind: NeedlessCollect,
}

impl Site {
    #[must_use]
    pub fn lower(call: &ast::MethodCallExpr) -> Option<Self> {
        if !call.name_ref().is_some_and(|name| name.text() == "collect") {
            return None;
        }
        if call.generic_arg_list().is_some_and(|arguments| {
            !arguments.syntax().descendants().any(|node| {
                ast::Type::cast(node).is_some_and(|ty| matches!(ty, ast::Type::InferType(_)))
            })
        }) {
            return None;
        }
        let mut argument = call.syntax().clone();
        while let Some(parent) = argument
            .parent()
            .filter(|node| ast::ParenExpr::can_cast(node.kind()))
        {
            argument = parent;
        }
        if let Some(parent) = argument.parent()
            && let Some(list) = ast::ArgList::cast(parent)
            && list.args().any(|item| item.syntax() == &argument)
        {
            let receiver = call.receiver()?;
            return Some(Self {
                range: TextRange::new(
                    receiver.syntax().text_range().end(),
                    call.syntax().text_range().end(),
                ),
                collect: call.syntax().text_range(),
                kind: NeedlessCollect::IntoIteratorArgument,
            });
        }
        let parent = call.syntax().parent()?;
        let (kind, end) = if let Some(consumer) = ast::MethodCallExpr::cast(parent.clone()) {
            let name = consumer.name_ref()?;
            let kind = match name.text() {
                "len" => NeedlessCollect::Length,
                "is_empty" => NeedlessCollect::Empty,
                "contains" => NeedlessCollect::Contains,
                _ => return None,
            };
            (kind, consumer.syntax().text_range().end())
        } else {
            let index = ast::IndexExpr::cast(parent)?;
            (NeedlessCollect::Index, index.syntax().text_range().end())
        };
        Some(Self {
            range: TextRange::new(call.name_ref()?.syntax().text_range().start(), end),
            collect: call.syntax().text_range(),
            kind,
        })
    }

    #[must_use]
    pub fn ask(self) -> Ask {
        crate::ask(self.collect, Want::NeedlessCollect(self.kind))
    }

    #[must_use]
    pub fn check(self, facts: &Facts) -> Option<Candidate> {
        let ask = self.ask();
        facts.holds(ask.span, ask.want).then_some(Candidate {
            range: self.range,
            lint: &LINT,
            message: "avoid using `collect()` when not needed",
        })
    }

    #[must_use]
    pub const fn has_empty_replacement(self) -> bool {
        matches!(self.kind, NeedlessCollect::IntoIteratorArgument)
    }
}

#[cfg(test)]
#[path = "tests/needless_collect.rs"]
mod tests;
