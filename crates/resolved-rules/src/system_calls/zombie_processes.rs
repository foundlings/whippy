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
    let expression = if let Some(call) = ast::MethodCallExpr::cast(node.clone()) {
        if !matches!(call.name_ref()?.text(), "unwrap" | "expect") {
            return None;
        }
        call.syntax().clone()
    } else if ast::TryExpr::can_cast(node.kind()) {
        node.clone()
    } else {
        return None;
    };
    let spawn = expression
        .descendants()
        .filter_map(ast::MethodCallExpr::cast)
        .find(|call| call.name_ref().is_some_and(|name| name.text() == "spawn"))?;
    if !unwaited(&expression) {
        return None;
    }
    let range = expression.text_range();
    Some(Site::new(
        &LINT,
        range,
        "not waiting on a spawned child process",
        Questions {
            definition: Some(asked(spawn.syntax().text_range(), Want::Definition)),
            receiver_type: Some(asked(range, Want::Type)),
            result_type: None,
        },
        prove,
    ))
}

fn prove(facts: &Facts, asks: Questions) -> bool {
    let Some(definition) = asks.definition.and_then(|ask| facts.definition(ask.span)) else {
        return false;
    };
    inherent(Some(definition), "process::Command", "spawn")
        && asks.receiver_type.is_some_and(|ask| matches!(facts.type_of(ask.span), Some(Type::Adt { origin: Origin::Builtin, path, .. }) if path == "process::Child"))
}

fn unwaited(expression: &ra_ap_syntax::SyntaxNode) -> bool {
    if expression
        .ancestors()
        .any(|parent| ast::ReturnExpr::can_cast(parent.kind()))
    {
        return false;
    }
    let Some(block) = expression.ancestors().find_map(ast::BlockExpr::cast) else {
        return false;
    };
    if exits_unconditionally_after(expression, &block) {
        return false;
    }
    let Some(statement) = expression.ancestors().find_map(ast::LetStmt::cast) else {
        return expression
            .ancestors()
            .any(|parent| ast::ExprStmt::cast(parent).is_some());
    };
    let Some(pattern) = statement.pat() else {
        return false;
    };
    if !statement
        .initializer()
        .is_some_and(|initializer| initializer.syntax().text_range() == expression.text_range())
    {
        return false;
    }
    let name = match pattern {
        ast::Pat::WildcardPat(_) => return true,
        ast::Pat::IdentPat(binding) => match binding.name() {
            Some(name) => name.text().to_string(),
            None => return false,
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
        | ast::Pat::TupleStructPat(_) => return false,
    };
    let Some(block) = statement
        .syntax()
        .ancestors()
        .find_map(ast::BlockExpr::cast)
    else {
        return false;
    };
    let after_binding = statement.syntax().text_range().end();
    for use_name in block.syntax().descendants().filter_map(ast::NameRef::cast) {
        if use_name.text() != name || use_name.syntax().text_range().start() <= after_binding {
            continue;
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
            if matches!(
                method_name.as_deref(),
                Some("wait" | "wait_with_output" | "try_wait")
            ) {
                return false;
            }
            if matches!(method_name.as_deref(), Some("id" | "kill")) {
                continue;
            }
            return false;
        }
        if use_name
            .syntax()
            .ancestors()
            .any(|parent| ast::FieldExpr::cast(parent.clone()).is_some())
        {
            continue;
        }
        if let Some(reference) = use_name.syntax().ancestors().find_map(ast::RefExpr::cast)
            && reference.mut_token().is_none()
        {
            continue;
        }
        if use_name.syntax().ancestors().any(|parent| {
            ast::ExprStmt::cast(parent.clone()).is_some_and(|statement| {
                statement
                    .expr()
                    .is_some_and(|expr| expr.syntax() == use_name.syntax())
            })
        }) {
            continue;
        }
        return false;
    }
    true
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
