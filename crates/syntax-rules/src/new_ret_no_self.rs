use ra_ap_syntax::{
    AstNode, SyntaxNode,
    ast::{self, HasName},
};
use whippy_candidate::Candidate;
use whippy_levels::{Level, Lint};
use crate::{
    item_span,
    method_signature::{bare_name, output},
    method_types::WrittenTypes,
};

pub static LINT: Lint<'static> = Lint {
    name: "clippy::new_ret_no_self",
    groups: &["clippy::style", "clippy::all"],
    default: Level::Warn,
};

#[must_use]
pub fn check(
    function: &ast::Fn,
    owner: &SyntaxNode,
    self_name: Option<&str>,
    types: &WrittenTypes,
) -> Option<Candidate> {
    if function.name()?.text() != "new" {
        return None;
    }
    if let Some(result) = output(function) {
        for ty in result
            .syntax()
            .descendants()
            .filter_map(ast::PathType::cast)
        {
            let path = ty.path()?;
            let name = path.segment()?.name_ref()?;
            let name = name.text();
            if name == "Self" || self_name.is_some_and(|this| this == name) {
                return None;
            }
            if bare_name(&ast::Type::PathType(ty)).is_none()
                || (types.shadows(owner, name)
                    && types.declaration(owner, name).is_none()
                    && !types.local_trait(owner, name))
            {
                // A qualified or imported type may be an alias for the implementor.
                return None;
            }
        }
        if result
            .syntax()
            .descendants()
            .any(|node| ast::MacroType::can_cast(node.kind()))
        {
            return None;
        }
    } else if function.ret_type().is_some() {
        return None;
    }
    Some(Candidate {
        lint: &LINT,
        range: item_span(function.syntax())?,
        message: "methods called `new` usually return `Self`",
    })
}

#[cfg(test)]
#[path = "tests/new_ret_no_self.rs"]
mod tests;
