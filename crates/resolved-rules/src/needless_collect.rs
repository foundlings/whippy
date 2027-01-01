use ra_ap_syntax::{AstNode, TextRange, ast, ast::{HasArgList, HasGenericArgs, HasName}};
use whippy_candidate::Candidate;
use whippy_evidence::{Ask, Facts, NeedlessCollect, Want};
use whippy_levels::{Level, Lint};

pub static LINT: Lint<'static> = Lint {
    name: "clippy::needless_collect",
    groups: &["clippy::nursery"],
    default: Level::Allow,
};

#[derive(Clone, Copy)]
pub struct Site {
    pub range: TextRange,
    collect: TextRange,
    kind: NeedlessCollect,
    indirect_edits: Option<[crate::SourceEdit; 2]>,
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
                indirect_edits: None,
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
            indirect_edits: None,
        })
    }

    /// Recognize a named collection with one adjacent supported method use.
    #[must_use]
    pub fn lower_indirect(call: &ast::MethodCallExpr) -> Option<Self> {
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
        let statement = ast::LetStmt::cast(call.syntax().parent()?)?;
        let binding = ast::IdentPat::cast(statement.pat()?)?;
        if binding.mut_token().is_some() {
            return None;
        }
        let name = binding.name()?.text().to_string();
        let block = statement
            .syntax()
            .ancestors()
            .find_map(ast::BlockExpr::cast)?;
        let mut uses = Vec::new();
        for method in block.syntax().descendants().filter_map(ast::MethodCallExpr::cast) {
            if method.receiver().is_some_and(|receiver| {
                ast::PathExpr::cast(receiver).and_then(|path| path.path()).is_some_and(|path| path.syntax().text().to_string() == name)
            }) {
                uses.push(method);
            }
        }
        let [consumer] = uses.as_slice() else { return None; };
        let consumer = consumer.clone();
        let statements = block.statements().collect::<Vec<_>>();
        let let_index = statements
            .iter()
            .position(|item| item.syntax() == statement.syntax())?;
        let next = statements.get(let_index.checked_add(1)?)?;
        if !consumer.syntax().ancestors().any(|ancestor| ancestor == next.syntax()) {
            return None;
        }
        if consumer
            .syntax()
            .ancestors()
            .skip(1)
            .take_while(|ancestor| *ancestor != next.syntax())
            .any(|ancestor| ast::BlockExpr::cast(ancestor).is_some())
        {
            return None;
        }
        let method = consumer.name_ref()?.text();
        if !matches!(method.as_str(), "len" | "is_empty" | "contains" | "into_iter") {
            return None;
        }
        let iterator = call.receiver()?;
        let iterator_text = iterator.syntax().text().to_string();
        let replacement = match method.as_str() {
            "len" => format!("{iterator_text}.count()"),
            "is_empty" => format!("{iterator_text}.next().is_none()"),
            "contains" => {
                let argument = consumer.arg_list()?.args().next()?;
                format!("{iterator_text}.any(|item| item == {})", argument.syntax().text())
            },
            "into_iter" => iterator_text,
            _ => return None,
        };
        let stmt_range = statement.syntax().text_range();
        let consumer_range = consumer.syntax().text_range();
        let edits = [
            crate::SourceEdit { range: consumer_range, replacement },
            crate::SourceEdit { range: stmt_range, replacement: String::new() },
        ];
        Some(Self {
            range: call.name_ref()?.syntax().text_range(),
            collect: call.syntax().text_range(),
            kind: NeedlessCollect::Indirect,
            indirect_edits: Some(edits),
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

    #[must_use]
    pub fn indirect_edits(&self) -> Option<&[crate::SourceEdit; 2]> {
        self.indirect_edits.as_ref()
    }
}

#[cfg(test)]
#[path = "tests/needless_collect.rs"]
mod tests;
