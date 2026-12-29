//! Detect a parameter passed unchanged only to direct recursive calls.
use ra_ap_syntax::ast::HasArgList as _;
use ra_ap_syntax::{AstNode, SyntaxNode, TextRange, ast, ast::HasName};
use whippy_candidate::Candidate;
use whippy_levels::{Level, Lint};

pub static LINT: Lint<'static> = Lint {
    name: "clippy::only_used_in_recursion",
    groups: &["clippy::complexity", "clippy::default"],
    default: Level::Warn,
};

pub fn check(node: &SyntaxNode) -> Vec<Candidate> {
    let Some(function) = ast::Fn::cast(node.clone()) else {
        return Vec::new();
    };
    let Some(name) = function.name() else {
        return Vec::new();
    };
    let Some(parameters) = function.param_list() else {
        return Vec::new();
    };
    if parameters.params().any(|parameter| {
        matches!(parameter.pat(), Some(ast::Pat::IdentPat(binding))
            if binding.name().is_some_and(|binding| binding.text() == name.text()))
    }) {
        return Vec::new();
    }
    let Some(body) = function.body() else {
        return Vec::new();
    };
    let calls: Vec<_> = body
        .syntax()
        .descendants()
        .filter_map(ast::CallExpr::cast)
        .filter(|call| {
            call.expr()
                .is_some_and(|callee| callee.syntax().text().to_string() == name.text())
        })
        .collect();
    if calls.is_empty() {
        return Vec::new();
    }
    parameters
        .params()
        .filter_map(|parameter| {
            let pattern = parameter.pat()?;
            let ident = ast::IdentPat::cast(pattern.syntax().clone())?;
            let spelling = ident.name()?.text().to_owned();
            if spelling.starts_with('_') {
                return None;
            }
            let may_write_through = matches!(parameter.ty(), Some(ast::Type::RefType(_)));
            let mut recursive_argument = false;
            let valid_uses = body
                .syntax()
                .descendants()
                .filter_map(ast::NameRef::cast)
                .filter(|reference| reference.text() == spelling)
                .all(|reference| {
                    if nested_function_use(&reference, &function) {
                        return true;
                    }
                    if calls.iter().any(|call| {
                        call.arg_list().is_some_and(|arguments| {
                            arguments.args().any(|argument| {
                                contains(
                                    argument.syntax().text_range(),
                                    reference.syntax().text_range(),
                                )
                            })
                        })
                    }) {
                        recursive_argument = true;
                        true
                    } else {
                        assignment_target_use(&reference, may_write_through)
                    }
                });
            (recursive_argument && valid_uses).then_some(Candidate {
                lint: &LINT,
                range: ident.name()?.syntax().text_range(),
                message: "parameter is only used in recursion",
            })
        })
        .collect()
}

fn contains(outer: TextRange, inner: TextRange) -> bool {
    outer.start() <= inner.start() && inner.end() <= outer.end()
}

fn nested_function_use(reference: &ast::NameRef, function: &ast::Fn) -> bool {
    reference
        .syntax()
        .ancestors()
        .find_map(ast::Fn::cast)
        .is_some_and(|nested| nested.syntax() != function.syntax())
}

fn assignment_target_use(reference: &ast::NameRef, may_write_through: bool) -> bool {
    reference
        .syntax()
        .ancestors()
        .find_map(ast::BinExpr::cast)
        .is_some_and(|assignment| {
            assignment
                .op_kind()
                .is_some_and(|operator| matches!(operator, ast::BinaryOp::Assignment { .. }))
                && assignment.lhs().is_some_and(|left| {
                    (!may_write_through || matches!(&left, ast::Expr::PathExpr(_)))
                        && contains(left.syntax().text_range(), reference.syntax().text_range())
                })
        })
}

#[cfg(test)]
#[path = "tests/only_used_in_recursion.rs"]
mod tests;
