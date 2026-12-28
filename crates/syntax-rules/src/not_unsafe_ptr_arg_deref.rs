use ra_ap_syntax::{
    AstNode, SyntaxNode, ast,
    ast::{HasArgList, HasName, HasVisibility},
};
use whippy_candidate::Candidate;
use whippy_levels::{Level, Lint};

pub static LINT: Lint<'static> = Lint {
    name: "clippy::not_unsafe_ptr_arg_deref",
    groups: &["clippy::correctness", "clippy::default"],
    default: Level::Deny,
};

/// Reports direct unsafe pointer operations on parameters in public safe functions.
pub fn check(node: &SyntaxNode) -> Vec<Candidate> {
    let Some(function) = ast::Fn::cast(node.clone()) else {
        return Vec::new();
    };
    if !function
        .visibility()
        .is_some_and(|visibility| visibility.pub_token().is_some())
        || function.unsafe_token().is_some()
    {
        return Vec::new();
    }
    let Some(root) = node.ancestors().last() else {
        return Vec::new();
    };
    let parameters = function
        .param_list()
        .into_iter()
        .flat_map(|list| list.params())
        .filter_map(|parameter| {
            let ast::Pat::IdentPat(binding) = parameter.pat()? else {
                return None;
            };
            let name = binding.name()?.text().to_owned();
            let ty = parameter.ty()?;
            if !raw_pointer_type(&ty, &root) {
                return None;
            }
            Some(name)
        })
        .collect::<Vec<_>>();
    if parameters.is_empty() {
        return Vec::new();
    }
    let Some(body) = function.body() else {
        return Vec::new();
    };
    let mut candidates = Vec::new();
    for dereference in body
        .syntax()
        .descendants()
        .filter_map(ast::PrefixExpr::cast)
    {
        if dereference.op_kind() != Some(ast::UnaryOp::Deref) {
            continue;
        }
        let Some(pointer_expression) = dereference.expr() else {
            continue;
        };
        let ast::Expr::PathExpr(path) = pointer_expression.clone() else {
            continue;
        };
        let Some(name) = path.path().and_then(|path| path.as_single_name_ref()) else {
            continue;
        };
        if parameters.iter().any(|parameter| parameter == name.text()) {
            candidates.push(Candidate {
                lint: &LINT,
                range: pointer_expression.syntax().text_range(),
                message: "this public function might dereference a raw pointer but is not marked `unsafe`",
            });
        }
    }
    for call in body.syntax().descendants().filter_map(ast::CallExpr::cast) {
        let Some(callee) = call.expr() else { continue };
        let ast::Expr::PathExpr(path) = callee else {
            continue;
        };
        let full_path = path.path().map(|path| path.syntax().text().to_string());
        let callee_name = path
            .path()
            .and_then(|path| path.segment())
            .and_then(|segment| segment.name_ref())
            .map(|name| name.text().to_owned());
        let known_standard = full_path.as_deref().is_some_and(|value| {
            matches!(
                value,
                "std::ptr::read"
                    | "std::ptr::read_unaligned"
                    | "core::ptr::read"
                    | "core::ptr::read_unaligned"
            )
        });
        if !known_standard
            || callee_name
                .as_deref()
                .is_none_or(|name| name != "read" && name != "read_unaligned")
        {
            continue;
        }
        for argument in call.arg_list().into_iter().flat_map(|list| list.args()) {
            if direct_parameter(argument.syntax(), &parameters) {
                candidates.push(Candidate {
                    lint: &LINT,
                    range: argument.syntax().text_range(),
                    message: "this public function might dereference a raw pointer but is not marked `unsafe`",
                });
            }
        }
    }
    for method in body
        .syntax()
        .descendants()
        .filter_map(ast::MethodCallExpr::cast)
    {
        if !method
            .name_ref()
            .is_some_and(|name| matches!(name.text(), "as_ref" | "as_mut"))
        {
            continue;
        }
        if let Some(receiver) = method.receiver()
            && direct_parameter(receiver.syntax(), &parameters)
        {
            candidates.push(Candidate {
                lint: &LINT,
                range: receiver.syntax().text_range(),
                message: "this public function might dereference a raw pointer but is not marked `unsafe`",
            });
        }
    }
    candidates
}

fn direct_parameter(node: &SyntaxNode, names: &[String]) -> bool {
    ast::Expr::cast(node.clone())
        .and_then(|expression| match expression {
            ast::Expr::PathExpr(path) => path
                .path()?
                .as_single_name_ref()
                .map(|name| name.text().to_owned()),
            _ => None,
        })
        .is_some_and(|name| names.iter().any(|candidate| candidate == &name))
}

fn raw_pointer_type(ty: &ast::Type, root: &SyntaxNode) -> bool {
    if matches!(ty, ast::Type::PtrType(_)) {
        return true;
    }
    let ast::Type::PathType(path) = ty else {
        return false;
    };
    let Some(name) = path.path().and_then(|path| path.as_single_name_ref()) else {
        return false;
    };
    root.descendants()
        .filter_map(ast::TypeAlias::cast)
        .find(|alias| {
            alias
                .name()
                .is_some_and(|alias_name| alias_name.text() == name.text())
        })
        .and_then(|alias| alias.ty())
        .is_some_and(|alias| matches!(alias, ast::Type::PtrType(_)))
}

#[path = "tests/not_unsafe_ptr_arg_deref.rs"]
#[cfg(test)]
mod tests;
