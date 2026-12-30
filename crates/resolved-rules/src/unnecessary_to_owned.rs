use ra_ap_syntax::{
    AstNode, SyntaxNode,
    ast::{self, HasArgList},
};
use whippy_evidence::Want;
use whippy_levels::{Level, Lint};
use crate::ownership_site::{Site, grouped, outside_group};

pub static LINT: Lint<'static> = Lint {
    name: "clippy::unnecessary_to_owned",
    groups: &["clippy::perf", "clippy::all"],
    default: Level::Warn,
};

fn iteration_target(node: &SyntaxNode, parent: &SyntaxNode) -> Option<SyntaxNode> {
    let conversion = grouped(node);
    if let Some(loop_) = ast::ForExpr::cast(parent.clone()) {
        return (loop_.iterable()?.syntax() == &conversion).then_some(conversion);
    }
    if let Some(method) = ast::MethodCallExpr::cast(parent.clone()) {
        return (method.name_ref()?.text() == "into_iter"
            && method.receiver()?.syntax() == &conversion)
            .then(|| method.syntax().clone());
    }
    let args = ast::ArgList::cast(parent.clone())?;
    let call = args.syntax().parent().and_then(ast::CallExpr::cast)?;
    let ast::Expr::PathExpr(callee) = call.expr()? else {
        return None;
    };
    (callee.path()?.segment()?.name_ref()?.text() == "into_iter"
        && args.args().any(|arg| arg.syntax() == &conversion))
    .then(|| call.syntax().clone())
}

fn utf8_borrow(parent: &SyntaxNode) -> Option<ast::RefExpr> {
    let args = ast::ArgList::cast(parent.clone())?;
    let call = args.syntax().parent().and_then(ast::CallExpr::cast)?;
    let ast::Expr::PathExpr(function) = call.expr()? else {
        return None;
    };
    if function.path()?.segment()?.name_ref()?.text() != "from_utf8" {
        return None;
    }
    let extracted = outside_group(call.syntax()).and_then(ast::MethodCallExpr::cast)?;
    if !matches!(extracted.name_ref()?.text(), "unwrap" | "expect") {
        return None;
    }
    outside_group(extracted.syntax()).and_then(ast::RefExpr::cast)
}

#[must_use]
pub fn lower(node: &SyntaxNode) -> Option<Site> {
    let call = ast::MethodCallExpr::cast(node.clone())?;
    let name = call.name_ref()?;
    if matches!(name.text(), "copied" | "cloned") {
        let parent = outside_group(node).and_then(ast::ForExpr::cast)?;
        let iterable = parent.iterable()?;
        if iterable.syntax() != &grouped(node)
            || call.arg_list()?.args().next().is_some()
            || !matches!(call.receiver()?, ast::Expr::MethodCallExpr(iter)
                if iter.name_ref().is_some_and(|name| name.text() == "iter"))
        {
            return None;
        }
        let message = if name.text() == "copied" {
            "unnecessary use of `copied`"
        } else {
            "unnecessary use of `cloned`"
        };
        return Some(Site::new(
            node,
            node,
            &LINT,
            Want::UnnecessaryToOwned,
            message,
        ));
    }
    let message = match name.text() {
        "to_owned" => "unnecessary use of `to_owned`",
        "to_string" => "unnecessary use of `to_string`",
        "to_vec" => "unnecessary use of `to_vec`",
        "to_path_buf" => "unnecessary use of `to_path_buf`",
        "to_os_string" => "unnecessary use of `to_os_string`",
        "into_owned" => "unnecessary use of `into_owned`",
        _ => return None,
    };
    if call.arg_list()?.args().next().is_some() {
        return None;
    }
    let target = outside_group(node)?;
    if matches!(name.text(), "to_owned" | "to_vec")
        && let Some(borrow) = utf8_borrow(&target)
    {
        return Some(Site::new(
            node,
            borrow.syntax(),
            &LINT,
            Want::UnnecessaryToOwned,
            "allocating a new `String` only to create a temporary `&str` from it",
        ));
    }
    let iteration = if matches!(name.text(), "to_owned" | "to_vec") {
        iteration_target(node, &target)
    } else {
        None
    };
    let range = if let Some(iteration) = iteration {
        iteration
    } else if ast::RefExpr::can_cast(target.kind()) {
        grouped(&target)
    } else if let Some(split) = ast::MethodCallExpr::cast(target.clone()) {
        if matches!(name.text(), "to_owned" | "to_string" | "to_vec")
            && split.name_ref()?.text() == "split"
            && split.receiver()?.syntax() == &grouped(node)
        {
            split.syntax().clone()
        } else if target
            .ancestors()
            .any(|parent| ast::CallExpr::can_cast(parent.kind()))
        {
            grouped(node)
        } else {
            return None;
        }
    } else if target
        .ancestors()
        .any(|parent| ast::CallExpr::can_cast(parent.kind()))
    {
        grouped(node)
    } else {
        return None;
    };
    Some(Site::new(
        node,
        &range,
        &LINT,
        Want::UnnecessaryToOwned,
        message,
    ))
}

#[cfg(test)]
#[path = "tests/unnecessary_to_owned.rs"]
mod tests;
