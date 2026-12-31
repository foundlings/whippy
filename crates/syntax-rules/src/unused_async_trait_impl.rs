//! Async trait and compatibility-profile inherent methods with no own await.
use ra_ap_syntax::{AstNode, SyntaxNode, TextRange, ast};
use whippy_candidate::Candidate;
use whippy_levels::{Level, Lint};

pub static LINT: Lint<'static> = Lint {
    name: "clippy::unused_async_trait_impl",
    groups: &["clippy::pedantic"],
    default: Level::Allow,
};

fn is_trait_implementation(function: &ast::Fn) -> bool {
    function
        .syntax()
        .parent()
        .and_then(|items| items.parent())
        .and_then(ast::Impl::cast)
        .is_some_and(|implementation| implementation.trait_().is_some())
}

fn is_inherent_implementation(function: &ast::Fn) -> bool {
    function
        .syntax()
        .parent()
        .and_then(|items| items.parent())
        .and_then(ast::Impl::cast)
        .is_some_and(|implementation| implementation.trait_().is_none())
}

fn has_supported_arguments(function: &ast::Fn) -> bool {
    function
        .param_list()
        .is_some_and(|parameters| parameters.params().next().is_none())
}

fn has_non_unit_output(function: &ast::Fn) -> bool {
    function
        .ret_type()
        .and_then(|return_type| return_type.ty())
        .is_some_and(|output| {
            matches!(
                output.syntax().text().to_string().as_str(),
                "u8" | "u16"
                    | "u32"
                    | "u64"
                    | "u128"
                    | "usize"
                    | "i8"
                    | "i16"
                    | "i32"
                    | "i64"
                    | "i128"
                    | "isize"
                    | "f32"
                    | "f64"
                    | "bool"
                    | "char"
            )
        })
}

fn has_never_receiver(function: &ast::Fn) -> bool {
    function
        .param_list()
        .is_some_and(|parameters| parameters.self_param().is_some())
        && function
            .syntax()
            .parent()
            .and_then(|items| items.parent())
            .and_then(ast::Impl::cast)
            .and_then(|implementation| implementation.self_ty())
            .is_some_and(|self_type| matches!(self_type, ast::Type::NeverType(_)))
}

fn is_nested_async(node: &SyntaxNode, function: &ast::Fn) -> bool {
    for ancestor in node.ancestors().skip(1) {
        if &ancestor == function.syntax() {
            return false;
        }
        if ast::Fn::can_cast(ancestor.kind()) {
            return true;
        }
        if ast::BlockExpr::cast(ancestor.clone()).is_some_and(|block| block.async_token().is_some())
            || ast::ClosureExpr::cast(ancestor)
                .is_some_and(|closure| closure.async_token().is_some())
        {
            return true;
        }
    }
    true
}

fn has_direct_await(function: &ast::Fn) -> bool {
    function.body().is_some_and(|body| {
        body.syntax()
            .descendants()
            .filter(|node| ast::AwaitExpr::can_cast(node.kind()))
            .any(|node| !is_nested_async(&node, function))
    })
}

fn is_stub(expression: &ast::Expr) -> bool {
    ast::MacroExpr::cast(expression.syntax().clone()).is_some_and(|call| {
        call.macro_call()
            .and_then(|call| call.path())
            .and_then(|path| path.segment())
            .and_then(|segment| segment.name_ref())
            .is_some_and(|name| matches!(name.text(), "todo" | "unimplemented"))
    })
}

fn has_stub_tail(function: &ast::Fn) -> bool {
    function.body().is_some_and(|body| {
        body.tail_expr().as_ref().is_some_and(is_stub)
            || body.statements().last().is_some_and(|statement| {
                let ast::Stmt::ExprStmt(statement) = statement else {
                    return false;
                };
                statement.expr().as_ref().is_some_and(is_stub)
            })
    })
}

/// Find written trait implementation methods whose `async` adds no await.
#[must_use]
pub fn collect(functions: &[ast::Fn]) -> Vec<Candidate> {
    functions
        .iter()
        .filter_map(|function| {
            let async_token = function.async_token()?;
            if !is_trait_implementation(function)
                || has_never_receiver(function)
                || has_direct_await(function)
                || has_stub_tail(function)
            {
                return None;
            }
            let body = function.body()?;
            Some(Candidate {
                lint: &LINT,
                range: TextRange::new(
                    async_token.text_range().start(),
                    body.syntax().text_range().end(),
                ),
                message: "unused `async` for async trait impl function with no `.await` statements",
            })
        })
        .collect()
}

/// Find written inherent async methods with a value tail in compatibility profiles.
#[must_use]
pub fn collect_inherent(functions: &[ast::Fn]) -> Vec<Candidate> {
    functions
        .iter()
        .filter_map(|function| {
            let async_token = function.async_token()?;
            if !is_inherent_implementation(function)
                || !has_supported_arguments(function)
                || !has_non_unit_output(function)
                || has_direct_await(function)
                || has_stub_tail(function)
            {
                return None;
            }
            let body = function.body()?;
            body.tail_expr()?;
            Some(Candidate {
                lint: &LINT,
                range: TextRange::new(
                    async_token.text_range().start(),
                    body.syntax().text_range().end(),
                ),
                message: "unused `async` for async trait impl function with no `.await` statements",
            })
        })
        .collect()
}

#[cfg(test)]
#[path = "tests/unused_async_trait_impl.rs"]
mod tests;
