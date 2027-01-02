use ra_ap_syntax::{
    AstNode, TextRange, ast,
    ast::{HasArgList, HasGenericArgs, HasName},
};
use whippy_candidate::Candidate;
use whippy_evidence::{Ask, Facts, NeedlessCollect, Want};
use whippy_levels::{Level, Lint};

pub static LINT: Lint<'static> = Lint {
    name: "clippy::needless_collect",
    groups: &["clippy::nursery"],
    default: Level::Allow,
};

#[derive(Clone)]
pub struct Site {
    pub range: TextRange,
    collect: TextRange,
    kind: NeedlessCollect,
    edits: Edits,
}

#[derive(Clone)]
enum Edits {
    None,
    Direct(crate::SourceEdit),
    Indirect([crate::SourceEdit; 2]),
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
                edits: Edits::None,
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
            let index = ast::IndexExpr::cast(parent.clone())?;
            (NeedlessCollect::Index, index.syntax().text_range().end())
        };
        let direct_edit = match kind {
            NeedlessCollect::Empty => Some(crate::SourceEdit {
                range: TextRange::new(call.name_ref()?.syntax().text_range().start(), end),
                replacement: "next().is_none()".to_owned(),
            }),
            NeedlessCollect::Contains => {
                let consumer = ast::MethodCallExpr::cast(parent)?;
                let argument = consumer.arg_list()?.args().next()?;
                let (prefix, expression) = match argument {
                    ast::Expr::RefExpr(reference) => ("", reference.expr()?),
                    other => ("*", other),
                };
                Some(crate::SourceEdit {
                    range: TextRange::new(call.name_ref()?.syntax().text_range().start(), end),
                    replacement: format!("any(|x| x == {prefix}{})", expression.syntax().text()),
                })
            },
            _ => None,
        };
        Some(Self {
            range: TextRange::new(call.name_ref()?.syntax().text_range().start(), end),
            collect: call.syntax().text_range(),
            kind,
            edits: direct_edit.map_or(Edits::None, Edits::Direct),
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
        let ast::Pat::IdentPat(binding) = statement.pat()? else {
            return None;
        };
        if binding.ref_token().is_some() || binding.pat().is_some()
        {
            return None;
        }
        let name = binding.name()?;
        let block = statement
            .syntax()
            .ancestors()
            .find_map(ast::BlockExpr::cast)?;
        let paths = block
            .syntax()
            .descendants()
            .filter_map(ast::PathExpr::cast)
            .filter(|path| {
                path.path()
                    .and_then(|path| path.as_single_name_ref())
                    .is_some_and(|found| found.text() == name.text())
            })
            .collect::<Vec<_>>();
        let [path] = paths.as_slice() else {
            return None;
        };
        let consumer = ast::MethodCallExpr::cast(path.syntax().parent()?)?;
        if !consumer
            .receiver()
            .is_some_and(|receiver| receiver.syntax() == path.syntax())
        {
            return None;
        }
        let header_loop = path.syntax().ancestors().find_map(|ancestor| {
            let (loop_syntax, condition) = if let Some(loop_) = ast::ForExpr::cast(ancestor.clone()) {
                (loop_.syntax().clone(), loop_.iterable())
            } else if let Some(loop_) = ast::WhileExpr::cast(ancestor.clone()) {
                (loop_.syntax().clone(), loop_.condition())
            } else {
                return None;
            };
            condition
                .filter(|condition| {
                    condition
                        .syntax()
                        .text_range()
                        .contains_range(consumer.syntax().text_range())
                })
                .map(|_| loop_syntax)
        });
        let use_statement = if let Some(loop_syntax) = header_loop {
            if loop_syntax.next_sibling().is_some()
                || consumer.name_ref().is_none_or(|method| method.text() != "len")
            {
                return None;
            }
            loop_syntax
        } else {
            if consumer.name_ref().is_none_or(|method| {
                !matches!(method.text(), "len" | "is_empty" | "contains" | "into_iter")
            })
                || path
                    .syntax()
                    .ancestors()
                    .filter(|ancestor| {
                        ast::ForExpr::can_cast(ancestor.kind())
                            || ast::WhileExpr::can_cast(ancestor.kind())
                            || ast::LoopExpr::can_cast(ancestor.kind())
                    })
                    .count()
                    > 1
            {
                return None;
            }
            consumer
                .syntax()
                .ancestors()
                .find(|ancestor| {
                    ancestor.parent().is_some_and(|parent| parent == block.syntax())
                        && (ast::ExprStmt::can_cast(ancestor.kind())
                            || ast::IfExpr::can_cast(ancestor.kind()))
                })?
        };
        if consumer.name_ref().is_some_and(|method| method.text() != "contains")
            && statement.syntax().next_sibling().as_ref() != Some(&use_statement)
        {
            return None;
        }
        let mut sibling = statement.syntax().next_sibling()?;
        while sibling != use_statement {
            let intervening = ast::LetStmt::cast(sibling.clone())?;
            let ast::Expr::MethodCallExpr(other_collect) = intervening.initializer()? else {
                return None;
            };
            if !other_collect
                .name_ref()
                .is_some_and(|method| method.text() == "collect")
                || !other_collect.receiver().is_some_and(|other_iterator| {
                    call.receiver().is_some_and(|iterator| {
                        iterator.syntax().text() == other_iterator.syntax().text()
                    })
                })
            {
                return None;
            }
            sibling = sibling.next_sibling()?;
        }
        if block.syntax().descendants().any(|node| {
            ast::MacroExpr::cast(node).is_some_and(|macro_call| {
                macro_call.syntax().text().to_string().contains(name.text())
            })
        }) {
            return None;
        }
        let method_name = consumer.name_ref()?;
        let method = method_name.text();
        let iterator = call.receiver()?;
        let iterator_text = iterator.syntax().text().to_string();
        let replacement = match method {
            "len" => format!("{iterator_text}.count()"),
            "is_empty" => format!("{iterator_text}.next().is_none()"),
            "contains" => {
                let ast::Expr::RefExpr(reference) = consumer.arg_list()?.args().next()? else {
                    return None;
                };
                let argument = reference.expr()?;
                format!("{iterator_text}.any(|x| x == {})", argument.syntax().text())
            },
            "into_iter" => iterator_text,
            _ => return None,
        };
        let stmt_range = statement.syntax().text_range();
        let consumer_range = consumer.syntax().text_range();
        let mut edits = [
            crate::SourceEdit {
                range: consumer_range,
                replacement,
            },
            crate::SourceEdit {
                range: stmt_range,
                replacement: String::new(),
            },
        ];
        if method != "into_iter" {
            edits.reverse();
        }
        Some(Self {
            range: call.name_ref()?.syntax().text_range(),
            collect: call.syntax().text_range(),
            kind: NeedlessCollect::Indirect,
            edits: Edits::Indirect(edits),
        })
    }

    #[must_use]
    pub fn ask(&self) -> Ask {
        crate::ask(self.collect, Want::NeedlessCollect(self.kind))
    }

    #[must_use]
    pub fn check(&self, facts: &Facts) -> Option<Candidate> {
        let ask = self.ask();
        facts.holds(ask.span, ask.want).then_some(Candidate {
            range: self.range,
            lint: &LINT,
            message: "avoid using `collect()` when not needed",
        })
    }

    #[must_use]
    pub const fn has_empty_replacement(&self) -> bool {
        matches!(self.kind, NeedlessCollect::IntoIteratorArgument)
    }

    #[must_use]
    pub fn indirect_edits(&self) -> Option<&[crate::SourceEdit; 2]> {
        match &self.edits {
            Edits::Indirect(edits) => Some(edits),
            _ => None,
        }
    }

    #[must_use]
    pub fn direct_edit(&self) -> Option<&crate::SourceEdit> {
        match &self.edits {
            Edits::Direct(edit) => Some(edit),
            _ => None,
        }
    }
}

#[cfg(test)]
#[path = "tests/needless_collect.rs"]
mod tests;
