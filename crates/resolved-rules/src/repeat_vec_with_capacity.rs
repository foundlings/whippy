pub static LINT: whippy_levels::Lint<'static> = whippy_levels::Lint {
    name: "clippy::repeat_vec_with_capacity",
    groups: &["clippy::suspicious", "clippy::all", "clippy::default"],
    default: whippy_levels::Level::Warn,
};

#[cfg(test)]
#[path = "tests/repeat_vec_with_capacity.rs"]
mod tests;

use crate::vector::{Required, Site, call_name, repeated_call, unparen, vec_macro};
use ra_ap_syntax::{
    AstNode, SyntaxNode,
    ast::{self, HasArgList},
};
use whippy_evidence::Want;

#[must_use]
pub fn macro_site(node: &SyntaxNode) -> Option<Site> {
    let call = vec_macro(node)?;
    if !repeated_call(&call, |name| name == "with_capacity") {
        return None;
    }
    // The semantic answer resolves both the macro and the written constructor.
    let range = node.text_range();
    let mut site = Site::new(
        &LINT,
        range,
        "repeating `Vec::with_capacity` using `vec![x; n]`, which does not retain capacity",
    );
    site.boolean(range, Want::RepeatVectorCapacity);
    Some(site)
}

#[must_use]
pub fn call_site(call: &ast::CallExpr) -> Option<Site> {
    if call_name(call)?.text() != "repeat" {
        return None;
    }
    let args = call.arg_list()?;
    let mut args = args.args();
    let ast::Expr::CallExpr(value) = unparen(args.next()?)? else {
        return None;
    };
    if call_name(&value)?.text() != "with_capacity" || args.next().is_some() {
        return None;
    }
    let range = call.syntax().text_range();
    let mut site = Site::new(
        &LINT,
        range,
        "repeating `Vec::with_capacity` using `iter::repeat`, which does not retain capacity",
    );
    site.minimum = Some((1, 28));
    site.boolean(range, Want::StandardRepeat);
    site.require(
        value.syntax().text_range(),
        Want::Definition,
        Required::InherentVec,
    );
    Some(site)
}
