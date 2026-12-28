use ra_ap_syntax::{
    AstNode, SyntaxNode,
    ast::{self, HasArgList},
};
use whippy_evidence::Want;
use whippy_levels::{Level, Lint};
use crate::ownership_site::{Site, grouped};

pub static LINT: Lint<'static> = Lint {
    name: "clippy::implicit_clone",
    groups: &["clippy::pedantic"],
    default: Level::Allow,
};

#[must_use]
pub fn lower(node: &SyntaxNode) -> Option<Site> {
    let call = ast::MethodCallExpr::cast(node.clone())?;
    let name = call.name_ref()?;
    if call.arg_list()?.args().next().is_some() {
        return None;
    }
    let message = match name.text() {
        "to_owned" => "implicitly cloning the receiver by calling `to_owned`",
        "to_string" => "implicitly cloning the receiver by calling `to_string`",
        "to_vec" => "implicitly cloning the receiver by calling `to_vec`",
        "to_path_buf" => "implicitly cloning the receiver by calling `to_path_buf`",
        "to_os_string" => "implicitly cloning the receiver by calling `to_os_string`",
        _ => return None,
    };
    Some(Site::new(
        node,
        &grouped(node),
        &LINT,
        Want::ImplicitClone,
        message,
    ))
}

#[cfg(test)]
#[path = "tests/implicit_clone.rs"]
mod tests;
