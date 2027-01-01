use ra_ap_syntax::ast::HasName as _;
use super::{Questions, Site, asked, inherent};
use ra_ap_syntax::{AstNode, ast};
use whippy_evidence::{Facts, Origin, Type, Want};
use whippy_levels::{Level, Lint};

pub static LINT: Lint<'static> = Lint {
    name: "clippy::zombie_processes",
    groups: &["clippy::suspicious", "clippy::all", "clippy::default"],
    default: Level::Warn,
};

pub fn lower(node: &ra_ap_syntax::SyntaxNode) -> Option<Site> {
    let (expression, direct_call) = if let Some(call) = ast::MethodCallExpr::cast(node.clone()) {
        if !matches!(call.name_ref()?.text(), "unwrap" | "expect") {
            return None;
        }
        (call.syntax().clone(), false)
    } else if ast::TryExpr::can_cast(node.kind()) {
        (node.clone(), false)
    } else if ast::CallExpr::can_cast(node.kind()) && directly_discarded(node) {
        (node.clone(), true)
    } else {
        return None;
    };
    let message = if direct_call {
        let block = expression.ancestors().find_map(ast::BlockExpr::cast)?;
        (!exits_unconditionally_after(&expression, &block)).then_some(UNWAITED)?
    } else {
        unwaited(&expression)?
    };
    let range = expression.text_range();
    let definition = if direct_call {
        None
    } else {
        let spawn = expression
            .descendants()
            .filter_map(ast::MethodCallExpr::cast)
            .find(|call| call.name_ref().is_some_and(|name| name.text() == "spawn"))?;
        Some(asked(spawn.syntax().text_range(), Want::Definition))
    };
    Some(Site::new(
        &LINT,
        range,
        message,
        Questions {
            definition,
            receiver_type: Some(asked(range, Want::Type)),
            result_type: None,
        },
        prove,
    ))
}

fn prove(facts: &Facts, asks: Questions) -> bool {
    let child = asks.receiver_type.is_some_and(|ask| {
        matches!(facts.type_of(ask.span), Some(Type::Adt { origin: Origin::Builtin, path, .. }) if path == "process::Child")
    });
    let standard_spawn = asks
        .definition
        .is_none_or(|ask| inherent(facts.definition(ask.span), "process::Command", "spawn"));
    child && standard_spawn
}

fn directly_discarded(expression: &ra_ap_syntax::SyntaxNode) -> bool {
    let Some(parent) = expression.parent() else {
        return false;
    };
    if let Some(statement) = ast::LetStmt::cast(parent.clone()) {
        return statement.initializer().is_some_and(|initializer| {
            initializer.syntax().text_range() == expression.text_range()
        }) && matches!(statement.pat(), Some(ast::Pat::WildcardPat(_)));
    }
    ast::ExprStmt::cast(parent)
        .and_then(|statement| statement.expr())
        .is_some_and(|written| written.syntax().text_range() == expression.text_range())
}

const UNWAITED: &str = "not waiting on a spawned child process";
fn unwaited(expression: &ra_ap_syntax::SyntaxNode) -> Option<&'static str> {
    let Some(block) = expression.ancestors().find_map(ast::BlockExpr::cast) else {
        return None;
    };
    if exits_unconditionally_after(expression, &block) {
        return None;
    }
    let Some(statement) = expression.ancestors().find_map(ast::LetStmt::cast) else {
        return expression
            .ancestors()
            .any(|parent| ast::ExprStmt::cast(parent).is_some())
            .then_some(UNWAITED);
    };
    let Some(pattern) = statement.pat() else {
        return None;
    };
    if !statement
        .initializer()
        .is_some_and(|initializer| initializer.syntax().text_range() == expression.text_range())
    {
        return None;
    }
    let name = match pattern {
        ast::Pat::WildcardPat(_) => return Some(UNWAITED),
        ast::Pat::IdentPat(binding) => match binding.name() {
            Some(name) => name.text().to_string(),
            None => return None,
        },
        ast::Pat::BoxPat(_)
        | ast::Pat::CfgPredPat(_)
        | ast::Pat::ConstBlockPat(_)
        | ast::Pat::DerefPat(_)
        | ast::Pat::LiteralPat(_)
        | ast::Pat::MacroPat(_)
        | ast::Pat::NotNull(_)
        | ast::Pat::OrPat(_)
        | ast::Pat::ParenPat(_)
        | ast::Pat::PathPat(_)
        | ast::Pat::RangePat(_)
        | ast::Pat::RecordPat(_)
        | ast::Pat::RefPat(_)
        | ast::Pat::RestPat(_)
        | ast::Pat::SlicePat(_)
        | ast::Pat::TuplePat(_)
        | ast::Pat::TupleStructPat(_) => return None,
    };
    let Some(block) = statement
        .syntax()
        .ancestors()
        .find_map(ast::BlockExpr::cast)
    else {
        return None;
    };
    let paths = analyze_block(
        &block,
        &name,
        statement.syntax().text_range().end(),
        vec![PathState::Pending],
    )?;
    if !paths
        .iter()
        .any(|path| matches!(path, PathState::Pending | PathState::ReturnedPending))
    {
        return None;
    }
    Some(
        if paths
            .iter()
            .any(|path| matches!(path, PathState::Waited | PathState::ReturnedWaited))
        {
            "spawned process is not `wait()`ed on in all code paths"
        } else {
            UNWAITED
        },
    )
}

#[derive(Clone, Copy, PartialEq, Eq)]
enum PathState {
    Pending,
    Waited,
    ReturnedPending,
    ReturnedWaited,
}

#[derive(Clone, Copy)]
enum ChildUse {
    Wait,
    Safe,
    Unknown,
}

fn analyze_block(
    block: &ast::BlockExpr,
    name: &str,
    after: ra_ap_syntax::TextSize,
    mut paths: Vec<PathState>,
) -> Option<Vec<PathState>> {
    let list = block.stmt_list()?;
    for statement in list.statements() {
        if statement.syntax().text_range().end() <= after {
            continue;
        }
        paths = match statement {
            ast::Stmt::ExprStmt(statement) => analyze_expr(&statement.expr()?, name, paths)?,
            ast::Stmt::LetStmt(statement) => {
                if statement.pat().is_some_and(|pattern| {
                    pattern
                        .syntax()
                        .descendants()
                        .filter_map(ast::IdentPat::cast)
                        .any(|binding| {
                            binding
                                .name()
                                .is_some_and(|binding_name| binding_name.text() == name)
                        })
                }) {
                    return None;
                }
                let Some(initializer) = statement.initializer() else {
                    continue;
                };
                analyze_expr(&initializer, name, paths)?
            },
            ast::Stmt::Item(_) => paths,
        };
    }
    if let Some(tail) = list.tail_expr() {
        paths = analyze_expr(&tail, name, paths)?;
    }
    Some(paths)
}

fn analyze_expr(
    expression: &ast::Expr,
    name: &str,
    paths: Vec<PathState>,
) -> Option<Vec<PathState>> {
    if let ast::Expr::IfExpr(branch) = expression {
        let condition = branch.condition()?;
        if condition
            .syntax()
            .descendants()
            .filter_map(ast::IdentPat::cast)
            .any(|binding| {
                binding
                    .name()
                    .is_some_and(|binding_name| binding_name.text() == name)
            })
        {
            return None;
        }
        let mut paths = apply_child_uses(condition.syntax(), name, paths)?;
        let then_paths = analyze_block(
            &branch.then_branch()?,
            name,
            ra_ap_syntax::TextSize::new(0),
            paths.clone(),
        )?;
        let else_paths = match branch.else_branch() {
            Some(ast::ElseBranch::Block(block)) => {
                analyze_block(&block, name, ra_ap_syntax::TextSize::new(0), paths)?
            },
            Some(ast::ElseBranch::IfExpr(nested)) => {
                analyze_expr(&ast::Expr::IfExpr(nested), name, paths)?
            },
            None => paths,
        };
        paths = then_paths;
        for state in else_paths {
            if !paths.contains(&state) {
                paths.push(state);
            }
        }
        return Some(paths);
    }
    if let ast::Expr::ReturnExpr(returned) = expression {
        let mut paths = if let Some(value) = returned.expr() {
            apply_child_uses(value.syntax(), name, paths)?
        } else {
            paths
        };
        for path in &mut paths {
            *path = match *path {
                PathState::Pending => PathState::ReturnedPending,
                PathState::Waited => PathState::ReturnedWaited,
                PathState::ReturnedPending | PathState::ReturnedWaited => *path,
            };
        }
        return Some(paths);
    }
    apply_child_uses(expression.syntax(), name, paths)
}

fn apply_child_uses(
    syntax: &ra_ap_syntax::SyntaxNode,
    name: &str,
    mut paths: Vec<PathState>,
) -> Option<Vec<PathState>> {
    if syntax
        .descendants()
        .any(|node| ast::IfExpr::can_cast(node.kind()))
    {
        return None;
    }
    let mut waited = false;
    for use_name in syntax.descendants().filter_map(ast::NameRef::cast) {
        if use_name.text() != name {
            continue;
        }
        let use_kind = child_use(&use_name, name);
        match use_kind {
            ChildUse::Wait => waited = true,
            ChildUse::Safe => {},
            ChildUse::Unknown => return None,
        }
    }
    if waited {
        for path in &mut paths {
            if matches!(path, PathState::Pending) {
                *path = PathState::Waited;
            }
        }
    }
    Some(paths)
}

fn child_use(use_name: &ast::NameRef, name: &str) -> ChildUse {
    if use_name.syntax().ancestors().any(|parent| {
        ast::ClosureExpr::cast(parent.clone()).is_some()
            || ast::LoopExpr::cast(parent.clone()).is_some()
            || ast::WhileExpr::cast(parent.clone()).is_some()
            || ast::ForExpr::cast(parent.clone()).is_some()
            || ast::MatchExpr::cast(parent.clone()).is_some()
            || ast::BinExpr::cast(parent.clone()).is_some()
            || ast::MacroCall::cast(parent.clone()).is_some()
            || ast::BlockExpr::cast(parent.clone())
                .is_some_and(|block| block.async_token().is_some())
    }) {
        return ChildUse::Unknown;
    }
    if let Some(method) = use_name
        .syntax()
        .ancestors()
        .find_map(ast::MethodCallExpr::cast)
        && method
            .receiver()
            .is_some_and(|receiver| receiver.syntax().text().to_string().trim() == name)
    {
        let method_name = method
            .name_ref()
            .map(|name_ref| name_ref.text().to_string());
        return match method_name.as_deref() {
            Some("wait" | "wait_with_output" | "try_wait") => ChildUse::Wait,
            Some("id" | "kill") => ChildUse::Safe,
            _ => ChildUse::Unknown,
        };
    }
    if use_name
        .syntax()
        .ancestors()
        .any(|parent| ast::FieldExpr::cast(parent.clone()).is_some())
    {
        return ChildUse::Safe;
    }
    if let Some(reference) = use_name.syntax().ancestors().find_map(ast::RefExpr::cast)
        && reference.mut_token().is_none()
    {
        return ChildUse::Safe;
    }
    if use_name.syntax().ancestors().any(|parent| {
        ast::ExprStmt::cast(parent.clone()).is_some_and(|statement| {
            statement
                .expr()
                .is_some_and(|expr| expr.syntax() == use_name.syntax())
        })
    }) {
        return ChildUse::Safe;
    }
    ChildUse::Unknown
}

fn exits_unconditionally_after(
    expression: &ra_ap_syntax::SyntaxNode,
    block: &ast::BlockExpr,
) -> bool {
    block
        .syntax()
        .descendants()
        .filter_map(ast::CallExpr::cast)
        .any(|call| {
            call.syntax().text_range().start() > expression.text_range().end()
                && call.expr().is_some_and(|callee| {
                    let written = callee.syntax().text().to_string();
                    written == "std::process::exit" || written == "std::process::abort"
                })
                && call
                    .syntax()
                    .ancestors()
                    .find_map(ast::BlockExpr::cast)
                    .is_some_and(|owner| owner.syntax().text_range() == block.syntax().text_range())
        })
}

#[cfg(test)]
#[path = "tests/zombie_processes.rs"]
mod tests;
