use ra_ap_syntax::{
    AstNode, SyntaxNode, ast,
    ast::{HasName},
};
use whippy_candidate::Candidate;

pub static LINT: whippy_levels::Lint<'static> = whippy_levels::Lint {
    name: "clippy::boxed_local",
    groups: &["clippy::default", "clippy::perf"],
    default: whippy_levels::Level::Warn,
};

pub fn check(node: &SyntaxNode) -> Vec<Candidate> {
    let Some(function) = ast::Fn::cast(node.clone()) else {
        return Vec::new();
    };
    let Some(body) = function.body() else {
        return Vec::new();
    };
    if function.abi().is_some_and(|abi| {
        !abi.string_token()
            .is_some_and(|token| token.text() == "\"Rust\"")
    }) || node
        .ancestors()
        .filter_map(ast::Impl::cast)
        .any(|implementation| implementation.trait_().is_some())
    {
        return Vec::new();
    }
    let Some(root) = node.ancestors().last() else {
        return Vec::new();
    };
    let shadowed = root.descendants().any(|item| {
        ast::Struct::cast(item.clone())
            .and_then(|value| value.name())
            .is_some_and(|name| name.text() == "Box")
            || ast::Enum::cast(item.clone())
                .and_then(|value| value.name())
                .is_some_and(|name| name.text() == "Box")
            || ast::TypeAlias::cast(item)
                .and_then(|value| value.name())
                .is_some_and(|name| name.text() == "Box")
    });
    let imported_shadow = root.descendants().filter_map(ast::Use::cast).any(|item| {
        let text = item.syntax().text().to_string();
        text.contains("Box")
            && !(text.contains("std::boxed::Box") || text.contains("alloc::boxed::Box"))
    });
    if shadowed || imported_shadow {
        return Vec::new();
    }
    function
        .param_list()
        .into_iter()
        .flat_map(|list| list.params())
        .filter_map(|parameter| {
            let binding = ast::IdentPat::cast(parameter.pat()?.syntax().clone())?;
            let name = binding.name()?.text().to_owned();
            if body
                .syntax()
                .descendants()
                .filter_map(ast::IdentPat::cast)
                .any(|local| {
                    local
                        .name()
                        .is_some_and(|local_name| local_name.text() == name.as_str())
                })
            {
                return None;
            }
            let text = parameter.ty()?.syntax().text().to_string();
            if !(text.starts_with("Box<i32>")
                || text.starts_with("Box<u32>")
                || text.starts_with("Box<bool>"))
            {
                return None;
            }
            let mut saw_use = false;
            for path in body.syntax().descendants().filter_map(ast::PathExpr::cast) {
                if nested_function_use(path.syntax(), body.syntax()) {
                    continue;
                }
                if !path
                    .path()
                    .and_then(|value| value.as_single_name_ref())
                    .is_some_and(|value| value.text() == name.as_str())
                {
                    continue;
                }
                if closure_use(path.syntax(), body.syntax()) {
                    return None;
                }
                let parent = path.syntax().parent()?;
                if !ast::PrefixExpr::cast(parent.clone())
                    .is_some_and(|prefix| prefix.op_kind() == Some(ast::UnaryOp::Deref))
                {
                    return None;
                }
                saw_use = true;
            }
            let has_named_use = body
                .syntax()
                .descendants()
                .filter_map(ast::PathExpr::cast)
                .any(|path| {
                    !nested_function_use(path.syntax(), body.syntax())
                        && path
                            .path()
                            .and_then(|value| value.as_single_name_ref())
                            .is_some_and(|value| value.text() == name.as_str())
                });
            (saw_use || !has_named_use).then_some(Candidate {
                lint: &LINT,
                range: binding.name()?.syntax().text_range(),
                message: "local variable doesn't need to be boxed here",
            })
        })
        .collect()
}

fn nested_function_use(path: &SyntaxNode, body: &SyntaxNode) -> bool {
    path.ancestors()
        .take_while(|ancestor| ancestor != body)
        .any(|ancestor| ast::Fn::can_cast(ancestor.kind()))
}

fn closure_use(path: &SyntaxNode, body: &SyntaxNode) -> bool {
    path.ancestors()
        .take_while(|ancestor| ancestor != body)
        .any(|ancestor| ast::ClosureExpr::can_cast(ancestor.kind()))
}

#[path = "tests/boxed_local.rs"]
#[cfg(test)]
mod tests;
