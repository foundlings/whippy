use ra_ap_syntax::{
    AstNode, SyntaxNode, ast,
    ast::{HasArgList, HasName},
};
use whippy_candidate::Candidate;
use whippy_levels::{Level, Lint};

pub static LINT: Lint<'static> = Lint {
    name: "clippy::from_raw_with_void_ptr",
    groups: &["clippy::default", "clippy::suspicious"],
    default: Level::Warn,
};

/// Checks direct smart-pointer `from_raw` calls whose argument type is visibly void.
pub fn check(node: &SyntaxNode) -> Option<Candidate> {
    let call = ast::CallExpr::cast(node.clone())?;
    if path_name(call.expr()?)? != "from_raw" {
        return None;
    }
    let arguments = call.arg_list()?.args().collect::<Vec<_>>();
    let [argument] = arguments.as_slice() else {
        return None;
    };
    let ty = argument
        .syntax()
        .ancestors()
        .filter_map(ast::CastExpr::cast)
        .next()
        .and_then(|cast| cast.ty())
        .or_else(|| parameter_type(argument.syntax()))
        .or_else(|| local_binding_type(node, argument.syntax()))?;
    let ast::Type::PtrType(pointer) = ty else {
        return None;
    };
    let pointee = pointer.ty()?.syntax().text().to_string();
    if !matches!(
        pointee.as_str(),
        "c_void" | "std::ffi::c_void" | "core::ffi::c_void"
    ) {
        return None;
    }
    let full = call.expr()?.syntax().text().to_string();
    let owner = full.rsplit("::").nth(1)?;
    let root = node.ancestors().last()?;
    let source = root.text().to_string();
    let standard_owner = match owner {
        "Box" => {
            full == "std::boxed::Box::from_raw"
                || full == "alloc::boxed::Box::from_raw"
                || (full == "Box::from_raw"
                    && !source.contains("struct Box")
                    && !source.contains("enum Box")
                    && !source.contains("type Box")
                    && !source.lines().any(|line| {
                        let line = line.trim();
                        line.starts_with("use ")
                            && line.contains("::Box")
                            && !line.starts_with("use std::boxed::Box")
                            && !line.starts_with("use alloc::boxed::Box")
                    }))
        },
        "Rc" => full == "std::rc::Rc::from_raw" || source.contains("use std::rc::Rc"),
        "Arc" => full == "std::sync::Arc::from_raw" || source.contains("use std::sync::Arc"),
        "Weak" => {
            full == "std::rc::Weak::from_raw"
                || full == "std::sync::Weak::from_raw"
                || source.contains("use std::rc::Weak")
                || source.contains("use std::sync::Weak")
        },
        _ => false,
    };
    let standard_void = pointee != "c_void"
        || source.contains("use std::ffi::c_void")
        || source.contains("use core::ffi::c_void");
    if !standard_owner || !standard_void {
        return None;
    }
    Some(Candidate {
        lint: &LINT,
        range: node.text_range(),
        message: "creating a smart pointer from a void raw pointer",
    })
}

fn parameter_type(node: &SyntaxNode) -> Option<ast::Type> {
    let ast::Expr::PathExpr(argument) = ast::Expr::cast(node.clone())? else {
        return None;
    };
    let name = argument.path()?.as_single_name_ref()?.text().to_owned();
    let function = node.ancestors().find_map(ast::Fn::cast)?;
    function.param_list()?.params().find_map(|parameter| {
        let ast::Pat::IdentPat(binding) = parameter.pat()? else {
            return None;
        };
        binding
            .name()
            .is_some_and(|binding| binding.text() == name)
            .then(|| parameter.ty())
            .flatten()
    })
}

fn local_binding_type(call: &SyntaxNode, argument: &SyntaxNode) -> Option<ast::Type> {
    let ast::Expr::PathExpr(path) = ast::Expr::cast(argument.clone())? else {
        return None;
    };
    let name = path.path()?.as_single_name_ref()?.text().to_owned();
    let function = call.ancestors().find_map(ast::Fn::cast)?;
    function
        .syntax()
        .descendants()
        .filter_map(ast::LetStmt::cast)
        .filter_map(|statement| {
            if statement.syntax().text_range().start() >= call.text_range().start() {
                return None;
            }
            let ast::Pat::IdentPat(binding) = statement.pat()? else {
                return None;
            };
            if !binding.name().is_some_and(|binding| binding.text() == name) {
                return None;
            }
            statement.ty().or_else(|| {
                let initializer = statement.initializer()?;
                ast::CastExpr::cast(initializer.syntax().clone())
                    .and_then(|cast| cast.ty())
                    .or_else(|| {
                        initializer
                            .syntax()
                            .descendants()
                            .filter_map(ast::CastExpr::cast)
                            .find_map(|cast| cast.ty())
                    })
            })
        })
        .last()
}

fn path_name(expression: ast::Expr) -> Option<String> {
    let ast::Expr::PathExpr(path) = expression else {
        return None;
    };
    let name = path.path()?.segment()?.name_ref()?.text().to_owned();
    Some(name)
}

#[path = "tests/from_raw_with_void_ptr.rs"]
#[cfg(test)]
mod tests;
