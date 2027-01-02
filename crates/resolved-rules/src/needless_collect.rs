use ra_ap_syntax::{
    AstNode, TextRange, ast,
    ast::{HasArgList, HasGenericArgs, HasName, RangeItem},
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

fn statement_expression(node: ra_ap_syntax::SyntaxNode) -> Option<ast::Expr> {
    if let Some(stmt) = ast::ExprStmt::cast(node.clone()) {
        stmt.expr()
    } else {
        ast::Expr::cast(node)
    }
}

fn shared_iter(expr: ast::Expr) -> Option<ast::NameRef> {
    let ast::Expr::MethodCallExpr(iter) = expr else {
        return None;
    };
    if iter.name_ref()?.text() != "iter" || iter.arg_list()?.args().next().is_some() {
        return None;
    }
    let ast::Expr::PathExpr(path) = iter.receiver()? else {
        return None;
    };
    path.path()?.as_single_name_ref()
}

fn macro_uses(node: &ra_ap_syntax::SyntaxNode, name: &str) -> bool {
    node.descendants()
        .filter_map(ast::MacroCall::cast)
        .any(|call| {
            call.syntax()
                .descendants_with_tokens()
                .filter_map(|e| e.into_token())
                .any(|token| {
                    token.text().trim_start_matches("r#") == name.trim_start_matches("r#")
                        || (token.text().contains('{')
                            && token.text().contains(name.trim_start_matches("r#")))
                })
        })
}

fn header_length(header: ast::Expr) -> Option<ast::MethodCallExpr> {
    let length = match header {
        ast::Expr::ForExpr(loop_) => {
            let ast::Expr::RangeExpr(range) = loop_.iterable()? else {
                return None;
            };
            if !matches!(range.start(), None | Some(ast::Expr::Literal(_))) {
                return None;
            }
            range.end()?
        },
        ast::Expr::WhileExpr(loop_) => match loop_.condition()? {
            ast::Expr::BinExpr(binary) if matches!(binary.op_kind()?, ast::BinaryOp::CmpOp(_)) => {
                match (binary.lhs()?, binary.rhs()?) {
                    (ast::Expr::Literal(_), other) | (other, ast::Expr::Literal(_)) => other,
                    _ => return None,
                }
            },
            ast::Expr::LetExpr(condition) => {
                let ast::Expr::CallExpr(call) = condition.expr()? else {
                    return None;
                };
                if call.expr()?.syntax().text() != "Some" {
                    return None;
                }
                let mut args = call.arg_list()?.args();
                let first = args.next()?;
                if args.next().is_some() {
                    return None;
                }
                first
            },
            _ => return None,
        },
        _ => return None,
    };
    let ast::Expr::MethodCallExpr(method) = length else {
        return None;
    };
    (method.name_ref()?.text() == "len" && method.arg_list()?.args().next().is_none())
        .then_some(method)
}

fn sibling_membership(
    call: &ast::MethodCallExpr,
    other: &ast::LetStmt,
) -> Option<ast::MethodCallExpr> {
    let ast::Expr::MethodCallExpr(map) = call.receiver()? else {
        return None;
    };
    if map.name_ref()?.text() != "map" {
        return None;
    }
    let source = shared_iter(map.receiver()?)?;
    let ast::Pat::IdentPat(binding) = other.pat()? else {
        return None;
    };
    if binding.name()?.text() == source.text() || binding.pat().is_some() {
        return None;
    }
    let ast::Expr::MethodCallExpr(second) = other.initializer()? else {
        return None;
    };
    if second.name_ref()?.text() != "collect"
        || second.receiver()?.syntax().text() != map.syntax().text()
    {
        return None;
    }
    let mut expression = statement_expression(other.syntax().next_sibling()?)?;
    if let ast::Expr::IfExpr(branch) = expression {
        let ast::Expr::BinExpr(condition) = branch.condition()? else {
            return None;
        };
        if !matches!(condition.op_kind()?, ast::BinaryOp::CmpOp(_))
            || !matches!(condition.lhs()?, ast::Expr::PathExpr(_))
            || !matches!(condition.rhs()?, ast::Expr::Literal(_))
        {
            return None;
        }
        let first = branch.then_branch()?.stmt_list()?.statements().next()?;
        expression = statement_expression(first.syntax().clone())?;
    }
    let ast::Expr::MethodCallExpr(method) = expression else {
        return None;
    };
    (method.name_ref()?.text() == "contains").then_some(method)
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
        if binding.ref_token().is_some() || binding.pat().is_some() {
            return None;
        }
        let name = binding.name()?;
        let next = statement.syntax().next_sibling()?;
        let consumer = if let Some(header) = ast::Expr::cast(next.clone())
            && matches!(header, ast::Expr::ForExpr(_) | ast::Expr::WhileExpr(_))
        {
            // Only a block tail is visited as a conditional loop by Clippy.
            // Restrict re-evaluation to a direct shared iterator on a local.
            shared_iter(call.receiver()?)?;
            let method = header_length(header)?;
            if macro_uses(&next, name.text()) {
                return None;
            }
            method
        } else {
            if binding.mut_token().is_some() {
                return None;
            }
            if let Some(other) = ast::LetStmt::cast(next.clone()) {
                let method = sibling_membership(call, &other)?;
                if other
                    .syntax()
                    .siblings(ra_ap_syntax::Direction::Next)
                    .any(|node| macro_uses(&node, name.text()))
                {
                    return None;
                }
                method
            } else {
                let mut expression = statement_expression(next)?;
                loop {
                    let ast::Expr::MethodCallExpr(method) = expression else {
                        return None;
                    };
                    expression = method.receiver()?;
                    if matches!(expression, ast::Expr::PathExpr(_)) {
                        break method;
                    }
                }
            }
        };
        let ast::Expr::PathExpr(path) = consumer.receiver()? else {
            return None;
        };
        if path.path()?.as_single_name_ref()?.text() != name.text() {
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
