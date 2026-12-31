use whippy_levels::{Level, Lint};

pub static LINT: Lint<'static> = Lint {
    name: "clippy::eager_transmute",
    groups: &["clippy::all", "clippy::default", "clippy::correctness"],
    default: Level::Deny,
};

pub const MESSAGE: &str =
    "this transmute is always evaluated eagerly, even if the condition is false";

use ra_ap_syntax::{AstNode, SyntaxNode, ast, ast::HasArgList};
use whippy_evidence::PointerCheck;
use crate::pointer_site::{Site, call_name};

#[must_use]
pub fn lower(node: &SyntaxNode) -> Option<Site> {
    let call = ast::CallExpr::cast(node.clone())?;
    let mut arguments = call.arg_list()?.args();
    (call_name(&call)?.text() == "transmute"
        && arguments.next().is_some()
        && arguments.next().is_none())
    .then(|| Site::new(node, node, PointerCheck::EagerTransmute, &LINT, MESSAGE))
}

#[path = "tests/eager_transmute.rs"]
#[cfg(test)]
mod tests;

pub struct LazyEdit {
    pub call: ra_ap_syntax::TextRange,
    pub method: ra_ap_syntax::TextRange,
    pub insertion: ra_ap_syntax::TextRange,
}

#[must_use]
pub fn lazy_edit(node: &SyntaxNode) -> Option<LazyEdit> {
    let method = ast::MethodCallExpr::cast(node.clone())?;
    let name = method.name_ref()?;
    if name.text() != "then_some" {
        return None;
    }
    let mut args = method.arg_list()?.args();
    let mut arg = args.next()?;
    if args.next().is_some() {
        return None;
    }
    let insertion = ra_ap_syntax::TextRange::empty(arg.syntax().text_range().start());
    #[expect(
        clippy::wildcard_enum_match_arm,
        reason = "Only recognized argument wrappers can be peeled"
    )]
    loop {
        arg = match arg {
            ast::Expr::BlockExpr(block) => block.stmt_list()?.tail_expr()?,
            ast::Expr::ParenExpr(group) => group.expr()?,
            ast::Expr::CallExpr(call) if call_name(&call)?.text() == "transmute" => {
                return Some(LazyEdit {
                    call: call.syntax().text_range(),
                    method: name.syntax().text_range(),
                    insertion,
                });
            },
            _ => return None,
        };
    }
}
