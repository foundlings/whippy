use ra_ap_syntax::{AstNode, SyntaxNode, TextRange, ast, ast::HasArgList};
use whippy_candidate::Candidate;
use whippy_evidence::{Answer, Ask, Facts, Origin, Owner, Type, Want};
use whippy_levels::{Level, Lint};

pub static LINT: Lint<'static> = Lint {
    name: "clippy::return_and_then",
    groups: &["clippy::restriction"],
    default: Level::Allow,
};

pub struct Site {
    pub range: TextRange,
    receiver: TextRange,
    temporary_owners: Vec<TextRange>,
    break_replacement: Option<String>,
}

impl Site {
    #[must_use]
    pub fn lower(node: &SyntaxNode) -> Option<Self> {
        let call = ast::MethodCallExpr::cast(node.clone())?;
        if call.name_ref()?.text() != "and_then" || call.arg_list()?.args().count() != 1 {
            return None;
        }
        let ast::Expr::ClosureExpr(_) = call.arg_list()?.args().next()? else {
            return None;
        };
        if !returned(&call) {
            return None;
        }
        let receiver = call.receiver()?;
        let temporary_owners = receiver
            .syntax()
            .descendants()
            .skip(1)
            .filter(|expression| {
                ast::CallExpr::can_cast(expression.kind())
                    || ast::MethodCallExpr::can_cast(expression.kind())
            })
            .map(|expression| expression.text_range())
            .collect();
        Some(Self {
            range: call.syntax().text_range(),
            receiver: receiver.syntax().text_range(),
            temporary_owners,
            break_replacement: break_replacement(&call),
        })
    }

    #[must_use]
    pub fn ask(&self) -> Ask {
        crate::ask(self.receiver, Want::Type)
    }

    #[must_use]
    pub fn method_ask(&self) -> Ask {
        crate::ask(self.range, Want::Definition)
    }

    pub fn questions(&self) -> impl Iterator<Item = Ask> + '_ {
        [self.ask(), self.method_ask()]
            .into_iter()
            .chain(self.temporary_asks())
    }

    #[must_use]
    pub fn temporary_asks(&self) -> impl Iterator<Item = Ask> + '_ {
        self.temporary_owners
            .iter()
            .map(|range| crate::ask(*range, Want::Type))
    }

    #[must_use]
    pub fn check(&self, facts: &Facts) -> Option<Candidate> {
        let receiver_ask = self.ask();
        let Some(Answer::Type(Type::Adt {
            origin: Origin::Builtin,
            path,
            arguments,
        })) = facts.answer(receiver_ask.span, receiver_ask.want)
        else {
            return None;
        };
        if !matches!(path.as_str(), "option::Option" | "result::Result") {
            return None;
        }
        if !matches!(
            facts.definition(self.method_ask().span),
            Some(whippy_evidence::Definition::Method {
                owner: Owner::Inherent { origin: Origin::Builtin, path: owner },
                name,
            }) if owner == path && name == "and_then"
        ) {
            return None;
        }
        let has_reference_payload = arguments
            .first()
            .is_some_and(|ty| matches!(ty, Type::Reference(_)));
        if has_reference_payload
            && self.temporary_asks().any(|owner_ask| {
                matches!(
                    facts.answer(owner_ask.span, owner_ask.want),
                    None | Some(Answer::Unavailable(_))
                        | Some(Answer::Type(Type::Adt { .. } | Type::Other | Type::Unknown))
                )
            })
        {
            return None;
        }
        Some(Candidate {
            lint: &LINT,
            range: self.range,
            message: "use the `?` operator instead of an `and_then` call",
        })
    }

    #[must_use]
    pub fn unresolved(&self, facts: &Facts) -> bool {
        let receiver_ask = self.ask();
        let Some(Answer::Type(Type::Adt {
            origin: Origin::Builtin,
            path,
            arguments,
        })) = facts.answer(receiver_ask.span, receiver_ask.want)
        else {
            return matches!(
                facts.answer(receiver_ask.span, receiver_ask.want),
                None | Some(Answer::Unavailable(_)) | Some(Answer::Type(Type::Unknown))
            );
        };
        if !matches!(path.as_str(), "option::Option" | "result::Result") {
            return false;
        }
        if facts.definition(self.method_ask().span).is_none() {
            return true;
        }
        if !arguments
            .first()
            .is_some_and(|ty| matches!(ty, Type::Reference(_)))
        {
            return false;
        }
        self.temporary_asks().any(|ask| {
            matches!(
                facts.answer(ask.span, ask.want),
                None | Some(Answer::Unavailable(_)) | Some(Answer::Type(Type::Unknown))
            )
        })
    }

    #[must_use]
    pub fn break_replacement(&self) -> Option<String> {
        self.break_replacement.clone()
    }
}

fn returned(call: &ast::MethodCallExpr) -> bool {
    let range = call.syntax().text_range();
    let mut current = call.syntax().clone();
    while let Some(parent) = current.parent() {
        if let Some(jump) = ast::BreakExpr::cast(parent.clone()) {
            let Some(target) = break_target(&jump) else {
                return false;
            };
            return returned_from_target(&target);
        }
        if let Some(return_expr) = ast::ReturnExpr::cast(parent.clone()) {
            return return_expr
                .expr()
                .is_some_and(|expression| expression.syntax().text_range().contains_range(range));
        }
        if let Some(statements) = ast::StmtList::cast(parent.clone()) {
            if !statements
                .tail_expr()
                .is_some_and(|tail| tail.syntax().text_range().contains_range(range))
            {
                return false;
            }
        } else if let Some(arm) = ast::MatchArm::cast(parent.clone()) {
            if !arm
                .expr()
                .is_some_and(|expression| expression.syntax().text_range().contains_range(range))
            {
                return false;
            }
        } else if let Some(branch) = ast::IfExpr::cast(parent.clone()) {
            if !if_branch_contains(&branch, range) {
                return false;
            }
        } else if let Some(matching) = ast::MatchExpr::cast(parent.clone()) {
            if !matching.match_arm_list().is_some_and(|arms| {
                arms.arms().any(|arm| {
                    arm.expr().is_some_and(|expression| {
                        expression.syntax().text_range().contains_range(range)
                    })
                })
            }) {
                return false;
            }
        } else if ast::Fn::can_cast(parent.kind()) || ast::ClosureExpr::can_cast(parent.kind()) {
            return true;
        } else if !ast::ParenExpr::can_cast(parent.kind())
            && !ast::BlockExpr::can_cast(parent.kind())
            && !ast::MatchArmList::can_cast(parent.kind())
        {
            return false;
        }
        current = parent;
    }
    false
}

fn returned_from_target(target: &SyntaxNode) -> bool {
    let range = target.text_range();
    let mut current = target.clone();
    while let Some(parent) = current.parent() {
        if let Some(return_expr) = ast::ReturnExpr::cast(parent.clone()) {
            return return_expr
                .expr()
                .is_some_and(|expression| expression.syntax().text_range().contains_range(range));
        }
        if let Some(statements) = ast::StmtList::cast(parent.clone()) {
            if !statements
                .tail_expr()
                .is_some_and(|tail| tail.syntax().text_range().contains_range(range))
            {
                return false;
            }
        } else if let Some(arm) = ast::MatchArm::cast(parent.clone()) {
            if !arm
                .expr()
                .is_some_and(|expression| expression.syntax().text_range().contains_range(range))
            {
                return false;
            }
        } else if let Some(branch) = ast::IfExpr::cast(parent.clone()) {
            if !if_branch_contains(&branch, range) {
                return false;
            }
        } else if let Some(matching) = ast::MatchExpr::cast(parent.clone()) {
            if !matching.match_arm_list().is_some_and(|arms| {
                arms.arms().any(|arm| {
                    arm.expr().is_some_and(|expression| {
                        expression.syntax().text_range().contains_range(range)
                    })
                })
            }) {
                return false;
            }
        } else if ast::Fn::can_cast(parent.kind()) || ast::ClosureExpr::can_cast(parent.kind()) {
            return true;
        } else if !ast::ParenExpr::can_cast(parent.kind())
            && !ast::BlockExpr::can_cast(parent.kind())
            && !ast::MatchArmList::can_cast(parent.kind())
        {
            return false;
        }
        current = parent;
    }
    false
}

fn break_target(jump: &ast::BreakExpr) -> Option<SyntaxNode> {
    let label = jump.lifetime().map(|name| name.syntax().text().to_string());
    for node in jump.syntax().ancestors().skip(1) {
        if ast::ClosureExpr::can_cast(node.kind()) || ast::Fn::can_cast(node.kind()) {
            return None;
        }
        let candidate = if let Some(block) = ast::BlockExpr::cast(node.clone()) {
            block.label()
        } else if let Some(looping) = ast::LoopExpr::cast(node.clone()) {
            looping.label()
        } else if let Some(looping) = ast::ForExpr::cast(node.clone()) {
            looping.label()
        } else if let Some(looping) = ast::WhileExpr::cast(node.clone()) {
            looping.label()
        } else {
            continue;
        };
        if let Some(label) = &label {
            if candidate
                .and_then(|candidate| candidate.lifetime())
                .is_some_and(|name| name.syntax().text() == label)
            {
                return Some(node);
            }
        } else if !ast::BlockExpr::can_cast(node.kind()) {
            return Some(node);
        }
    }
    None
}

fn break_replacement(call: &ast::MethodCallExpr) -> Option<String> {
    let closure = call.arg_list()?.args().next()?;
    let ast::Expr::ClosureExpr(closure) = closure else {
        return None;
    };
    let body = closure.body()?.expr()?;
    let text = body.syntax().text().to_string();
    if matches!(body, ast::Expr::BlockExpr(_))
        || text.contains('\n')
        || !closure
            .param_list()
            .is_some_and(|params| params.params().count() == 1)
        || direct_some_or_ok(&text)
    {
        return None;
    }
    let jump = call.syntax().ancestors().find_map(ast::BreakExpr::cast)?;
    let source_node = jump.syntax().ancestors().last()?;
    let source = source_node.text().to_string();
    let offset = usize::from(jump.syntax().text_range().start());
    let line_start = source.get(..offset)?.rfind('\n').map_or(0, |index| index + 1);
    let base_indent: String = source
        .get(line_start..offset)?
        .chars()
        .take_while(|character| matches!(character, ' ' | '\t'))
        .collect();
    let inner_indent = format!("{base_indent}    ");
    let arg = closure.param_list()?.params().next()?.pat()?.syntax().text().to_string();
    let recv = call.receiver()?.syntax().text().to_string();
    Some(format!(
        "({{\n{inner_indent}let {arg} = {recv}?;\n{inner_indent}{text}\n{base_indent}}})"
    ))
}

fn direct_some_or_ok(body: &str) -> bool {
    let trimmed = body.trim_start();
    trimmed.starts_with("Some(") || trimmed.starts_with("Ok(")
}

fn if_branch_contains(branch: &ast::IfExpr, range: TextRange) -> bool {
    branch
        .then_branch()
        .is_some_and(|block| block.syntax().text_range().contains_range(range))
        || branch.else_branch().is_some_and(|other| match other {
            ast::ElseBranch::Block(block) => block.syntax().text_range().contains_range(range),
            ast::ElseBranch::IfExpr(nested) => nested.syntax().text_range().contains_range(range),
        })
}

#[cfg(test)]
#[path = "tests/return_and_then.rs"]
mod tests;
