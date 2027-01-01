use ra_ap_syntax::{
    AstNode, SyntaxNode, ast,
    ast::{HasName, HasGenericParams, HasTypeBounds, HasArgList},
};
use whippy_candidate::Candidate;

pub static LINT: whippy_levels::Lint<'static> = whippy_levels::Lint {
    name: "clippy::needless_borrows_for_generic_args",
    groups: &["clippy::default", "clippy::style"],
    default: whippy_levels::Level::Warn,
};

#[cfg(test)]
std::thread_local! {
    static LOOKUPS: std::cell::Cell<usize> = const { std::cell::Cell::new(0) };
}

pub fn check(node: &SyntaxNode) -> Vec<Candidate> {
    if let Some(method) = ast::MethodCallExpr::cast(node.clone()) {
        return command_arguments(&method, node);
    }
    let Some(call) = ast::CallExpr::cast(node.clone()) else {
        return Vec::new();
    };
    if !call.arg_list().is_some_and(|list| {
        list.args()
            .filter_map(shared_borrow)
            .any(|expression| matches!(expression, ast::Expr::PathExpr(_)))
    }) {
        return Vec::new();
    }
    let Some(ast::Expr::PathExpr(callee)) = call.expr() else {
        return Vec::new();
    };
    if callee.path().is_some_and(|path| {
        path.syntax()
            .descendants()
            .any(|node| ast::GenericArgList::can_cast(node.kind()))
    }) {
        return Vec::new();
    }
    let Some(name) = callee.path().and_then(|path| path.as_single_name_ref()) else {
        return Vec::new();
    };
    #[cfg(test)]
    LOOKUPS.with(|count| count.set(count.get().saturating_add(1)));
    let Some(root) = node.ancestors().last() else {
        return Vec::new();
    };
    let mut matching = root
        .descendants()
        .filter_map(ast::Fn::cast)
        .filter(|function| {
            function
                .name()
                .is_some_and(|candidate| candidate.text() == name.text())
        });
    let Some(function) = matching.next() else {
        return Vec::new();
    };
    if matching.next().is_some() {
        return Vec::new();
    }
    let custom_copy = root.descendants().any(|item| {
        ast::Trait::cast(item.clone())
            .and_then(|value| value.name())
            .is_some_and(|name| name.text() == "Copy")
            || item.text().to_string().contains("trait Copy")
    }) || root.descendants().filter_map(ast::Use::cast).any(|item| {
        let text = item.syntax().text().to_string();
        text.contains("Copy")
            && !(text.contains("std::marker::Copy") || text.contains("core::marker::Copy"))
    });
    if custom_copy {
        return Vec::new();
    }
    let copy_type = function
        .generic_param_list()
        .into_iter()
        .flat_map(|parameters| parameters.generic_params())
        .filter_map(|parameter| {
            let ast::GenericParam::TypeParam(parameter) = parameter else {
                return None;
            };
            let name = parameter.name()?.text().to_owned();
            let copy_bound = parameter.type_bound_list().is_some_and(|bounds| {
                let bounds = bounds.bounds().collect::<Vec<_>>();
                bounds.len() == 1
                    && bounds.first().is_some_and(|bound| {
                        matches!(
                            bound.syntax().text().to_string().as_str(),
                            "Copy" | "std::marker::Copy" | "core::marker::Copy"
                        )
                    })
            });
            copy_bound.then_some(name)
        })
        .next();
    let Some(copy_type) = copy_type else {
        return Vec::new();
    };
    if function.syntax().text().to_string().contains("where") {
        return Vec::new();
    }
    let formal_parameters = function
        .param_list()
        .into_iter()
        .flat_map(|list| list.params())
        .collect::<Vec<_>>();
    let Some(caller) = node.ancestors().find_map(ast::Fn::cast) else {
        return Vec::new();
    };
    if caller.body().is_some_and(|body| {
        body.syntax()
            .descendants()
            .filter_map(ast::IdentPat::cast)
            .any(|binding| {
                binding
                    .name()
                    .is_some_and(|binding_name| binding_name.text() == name.text())
            })
    }) {
        return Vec::new();
    }
    let parameters = caller
        .param_list()
        .into_iter()
        .flat_map(|list| list.params())
        .collect::<Vec<_>>();
    let arguments = call
        .arg_list()
        .into_iter()
        .flat_map(|list| list.args())
        .collect::<Vec<_>>();
    formal_parameters
        .into_iter()
        .zip(arguments)
        .filter_map(|(formal, argument)| {
            if formal
                .ty()
                .is_none_or(|ty| ty.syntax().text().to_string() != copy_type)
            {
                return None;
            }
            let ast::Expr::PathExpr(path) = shared_borrow(argument.clone())? else {
                return None;
            };
            let spelling = path.path()?.as_single_name_ref()?;
            let value_name = spelling.text();
            let simple_copy = parameters.iter().any(|parameter| {
                let binding_name = parameter
                    .pat()
                    .and_then(|pat| ast::IdentPat::cast(pat.syntax().clone()))
                    .and_then(|binding| binding.name())
                    .is_some_and(|binding| binding.text() == value_name);
                let ty = parameter.ty().map(|ty| ty.syntax().text().to_string());
                binding_name
                    && ty.is_some_and(|text| {
                        matches!(
                            text.as_str(),
                            "i8" | "i16"
                                | "i32"
                                | "i64"
                                | "u8"
                                | "u16"
                                | "u32"
                                | "u64"
                                | "bool"
                                | "char"
                        )
                    })
            });
            simple_copy.then_some(Candidate {
                lint: &LINT,
                range: argument.syntax().text_range(),
                message: "the borrowed expression implements the required traits",
            })
        })
        .collect()
}

fn command_arguments(method: &ast::MethodCallExpr, node: &SyntaxNode) -> Vec<Candidate> {
    if !method.name_ref().is_some_and(|name| name.text() == "args") {
        return Vec::new();
    }
    let candidates = method
        .arg_list()
        .into_iter()
        .flat_map(|list| list.args())
        .filter_map(|argument| {
            string_array(shared_borrow(argument.clone())?).then_some(Candidate {
                lint: &LINT,
                range: argument.syntax().text_range(),
                message: "the borrowed expression implements the required traits",
            })
        })
        .collect::<Vec<_>>();
    if candidates.is_empty() {
        return Vec::new();
    }
    #[cfg(test)]
    LOOKUPS.with(|count| count.set(count.get().saturating_add(1)));
    if !crate::msrv::supports_at(node, (1, 53)) {
        return Vec::new();
    }
    if !method.receiver().is_some_and(|receiver| {
        receiver
            .syntax()
            .text()
            .to_string()
            .contains("Command::new")
    }) {
        return Vec::new();
    }
    let Some(root) = node.ancestors().last() else {
        return Vec::new();
    };
    let imports = root
        .descendants()
        .filter_map(ast::Use::cast)
        .map(|item| item.syntax().text().to_string())
        .collect::<Vec<_>>();
    let standard_import = imports
        .iter()
        .any(|text| text.contains("std::process::Command"));
    let imported_shadow = imports
        .iter()
        .any(|text| text.contains("Command") && !text.contains("std::process::Command"));
    if !standard_import || imported_shadow {
        return Vec::new();
    }
    if root.descendants().any(|item| {
        ast::Struct::cast(item.clone())
            .and_then(|value| value.name())
            .is_some_and(|name| name.text() == "Command")
            || ast::Enum::cast(item.clone())
                .and_then(|value| value.name())
                .is_some_and(|name| name.text() == "Command")
            || ast::TypeAlias::cast(item)
                .and_then(|value| value.name())
                .is_some_and(|name| name.text() == "Command")
    }) {
        return Vec::new();
    }
    candidates
}

fn shared_borrow(argument: ast::Expr) -> Option<ast::Expr> {
    let ast::Expr::RefExpr(reference) = argument else {
        return None;
    };
    if reference.mut_token().is_some() {
        return None;
    }
    reference.expr()
}

fn string_array(expression: ast::Expr) -> bool {
    let ast::Expr::ArrayExpr(array) = expression else {
        return false;
    };
    let ast::ArrayExprKind::ElementList(elements) = array.kind() else {
        return false;
    };
    let mut elements = elements.peekable();
    elements.peek().is_some() && elements.all(|element| {
        matches!(element, ast::Expr::Literal(literal) if matches!(literal.kind(), ast::LiteralKind::String(_)))
    })
}

#[path = "tests/needless_borrows_for_generic_args.rs"]
#[cfg(test)]
mod tests;

#[must_use]
pub fn temporary(range: ra_ap_syntax::TextRange, proven: bool) -> Option<Candidate> {
    proven.then_some(Candidate {
        lint: &LINT,
        range,
        message: "the borrowed expression implements the required traits",
    })
}

#[must_use]
pub fn path_literal(range: ra_ap_syntax::TextRange, proven: bool) -> Option<Candidate> {
    proven.then_some(Candidate {
        lint: &LINT,
        range,
        message: "the borrowed expression implements the required traits",
    })
}
