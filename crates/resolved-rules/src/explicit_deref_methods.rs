use crate::ownership_site::{Site, grouped};
use ra_ap_syntax::{AstNode, SyntaxNode, ast};
use whippy_evidence::Want;
use whippy_levels::{Level, Lint};

pub static LINT: Lint<'static> = Lint {
    name: "clippy::explicit_deref_methods",
    groups: &["clippy::pedantic"],
    default: Level::Warn,
};

#[must_use]
pub fn lower(node: &SyntaxNode) -> Option<Site> {
    let (call, method_name) = if let Some(method) = ast::MethodCallExpr::cast(node.clone()) {
        let name = method.name_ref()?.text();
        (method.syntax().clone(), name)
    } else if let Some(call) = ast::CallExpr::cast(node.clone()) {
        let ast::Expr::PathExpr(path) = call.expr()? else {
            return None;
        };
        let name = path.path()?.segment()?.name_ref()?.text();
        (call.syntax().clone(), name)
    } else {
        return None;
    };
    if !matches!(method_name.as_str(), "deref" | "deref_mut") {
        return None;
    }
    if node.ancestors().skip(1).filter_map(ast::MethodCallExpr::cast).any(|outer| {
        outer.receiver().is_some_and(|receiver| {
            receiver.syntax().text_range().contains_range(call.text_range())
        })
    }) {
        return None;
    }
    let target = grouped(node);
    Some(Site::new(
        node,
        &target,
        &LINT,
        Want::DerefMethod,
        if method_name == "deref" {
            "explicit `deref` method call"
        } else {
            "explicit `deref_mut` method call"
        },
    ))
}
