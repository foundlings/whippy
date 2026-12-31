use ra_ap_syntax::{
    AstNode, SyntaxNode, ast,
    ast::{HasArgList, HasGenericArgs, HasName},
};
use whippy_candidate::Candidate;

pub static LINT: whippy_levels::Lint<'static> = whippy_levels::Lint {
    name: "clippy::unnecessary_mut_passed",
    groups: &["clippy::default", "clippy::style"],
    default: whippy_levels::Level::Warn,
};

#[must_use]
pub fn check(node: &SyntaxNode) -> Vec<Candidate> {
    if let Some(call) = ast::CallExpr::cast(node.clone()) {
        return check_function_call(&call, node);
    }
    if let Some(call) = ast::MethodCallExpr::cast(node.clone()) {
        return check_method_call(&call, node);
    }
    Vec::new()
}

fn check_function_call(call: &ast::CallExpr, node: &SyntaxNode) -> Vec<Candidate> {
    let Some(ast::Expr::PathExpr(callee)) = call.expr() else {
        return Vec::new();
    };
    let Some(name) = callee.path().and_then(|path| path.as_single_name_ref()) else {
        return Vec::new();
    };
    let Some(root) = node.ancestors().last() else {
        return Vec::new();
    };
    let imported_name = format!("::{}", name.text());
    if root
        .descendants()
        .filter_map(ast::Use::cast)
        .any(|item| item.syntax().text().to_string().contains(&imported_name))
    {
        return Vec::new();
    }
    let Some(parameters) = function_pointer_parameters(&root, name.text(), node)
        .or_else(|| free_function_parameters(&root, name.text()))
    else {
        return Vec::new();
    };
    let arguments = call
        .arg_list()
        .into_iter()
        .flat_map(|list| list.args())
        .collect::<Vec<_>>();
    candidates(parameters, arguments)
}

fn check_method_call(call: &ast::MethodCallExpr, node: &SyntaxNode) -> Vec<Candidate> {
    let Some(name) = call.name_ref() else {
        return Vec::new();
    };
    let Some(root) = node.ancestors().last() else {
        return Vec::new();
    };
    let Some(function) = matching_method(&root, name.text(), call.receiver().as_ref(), node) else {
        return Vec::new();
    };
    let Some(list) = function.param_list() else {
        return Vec::new();
    };
    let mut parameters = Vec::new();
    if list.self_param().is_some() {
        parameters.push(ParamType::ReceiverShared(list.self_param().is_some_and(
            |receiver| matches!(receiver.kind(), ast::SelfParamKind::Ref),
        )));
    }
    parameters.extend(list.params().map(|parameter| {
        parameter
            .ty()
            .map_or(ParamType::Unknown, ParamType::Explicit)
    }));
    let Some(receiver) = call.receiver() else {
        return Vec::new();
    };
    let mut arguments = vec![receiver];
    arguments.extend(call.arg_list().into_iter().flat_map(|list| list.args()));
    candidates(parameters, arguments)
}

enum ParamType {
    Explicit(ast::Type),
    ReceiverShared(bool),
    Unknown,
}

fn candidates(parameters: Vec<ParamType>, arguments: Vec<ast::Expr>) -> Vec<Candidate> {
    parameters
        .into_iter()
        .zip(arguments)
        .filter_map(|(parameter, argument)| {
            let (shared, receiver) = match parameter {
                ParamType::Explicit(ast::Type::RefType(reference)) => {
                    (reference.mut_token().is_none(), false)
                },
                ParamType::Explicit(ast::Type::PtrType(pointer)) => (
                    pointer.const_token().is_some() && pointer.mut_token().is_none(),
                    false,
                ),
                ParamType::Explicit(_) | ParamType::Unknown => (false, false),
                ParamType::ReceiverShared(shared) => (shared, true),
            };
            let reference = peel_parens(argument.clone());
            let ast::Expr::RefExpr(reference) = reference else {
                return None;
            };
            (shared && reference.mut_token().is_some() && reference.raw_token().is_none())
                .then_some(Candidate {
                    lint: &LINT,
                    range: if receiver {
                        argument.syntax().text_range()
                    } else {
                        reference.syntax().text_range()
                    },
                    message: "this function does not need a mutable reference",
                })
        })
        .collect()
}

fn peel_parens(mut expression: ast::Expr) -> ast::Expr {
    while let ast::Expr::ParenExpr(parenthesized) = &expression {
        let Some(inner) = parenthesized.expr() else {
            break;
        };
        expression = inner;
    }
    expression
}

fn free_function_parameters(root: &SyntaxNode, name: &str) -> Option<Vec<ParamType>> {
    let mut functions = root
        .descendants()
        .filter_map(ast::Fn::cast)
        .filter(|function| {
            function
                .name()
                .is_some_and(|candidate| candidate.text() == name)
                && function
                    .syntax()
                    .ancestors()
                    .find_map(ast::Impl::cast)
                    .is_none()
                && function
                    .syntax()
                    .ancestors()
                    .find_map(ast::Trait::cast)
                    .is_none()
        });
    let function = functions.next()?;
    if functions.next().is_some() {
        return None;
    }
    Some(
        function
            .param_list()?
            .params()
            .map(|parameter| {
                parameter
                    .ty()
                    .map_or(ParamType::Unknown, ParamType::Explicit)
            })
            .collect(),
    )
}

fn function_pointer_parameters(
    root: &SyntaxNode,
    name: &str,
    call: &SyntaxNode,
) -> Option<Vec<ParamType>> {
    let caller = call.ancestors().find_map(ast::Fn::cast)?;
    let caller_block = call.ancestors().find_map(ast::BlockExpr::cast)?;
    let call_start = call.text_range().start();
    let local = root
        .descendants()
        .filter_map(ast::LetStmt::cast)
        .filter(|local| {
            local.syntax().text_range().end() <= call_start
                && local
                    .syntax()
                    .ancestors()
                    .find_map(ast::Fn::cast)
                    .is_some_and(|owner| owner.syntax() == caller.syntax())
                && local
                    .syntax()
                    .ancestors()
                    .find_map(ast::BlockExpr::cast)
                    .is_some_and(|block| block.syntax() == caller_block.syntax())
                && local
                    .pat()
                    .and_then(|pattern| ast::IdentPat::cast(pattern.syntax().clone()))
                    .and_then(|pattern| pattern.name())
                    .is_some_and(|binding| binding.text() == name)
        })
        .max_by_key(|local| local.syntax().text_range().end())?;
    let ast::Type::FnPtrType(function) = local.ty()? else {
        return None;
    };
    Some(
        function
            .param_list()?
            .params()
            .map(|parameter| {
                parameter
                    .ty()
                    .map_or(ParamType::Unknown, ParamType::Explicit)
            })
            .collect(),
    )
}

fn simple_path_name(path: ast::Path) -> Option<String> {
    let name = path.as_single_name_ref()?;
    if path
        .segments()
        .any(|segment| segment.generic_arg_list().is_some())
    {
        return None;
    }
    Some(name.text().to_owned())
}

fn parameter_type_name(caller: &ast::Fn, receiver_name: &str) -> Option<String> {
    caller.param_list()?.params().find_map(|parameter| {
        let ast::Pat::IdentPat(binding) = parameter.pat()? else {
            return None;
        };
        if binding.pat().is_some()
            || binding.ref_token().is_some()
            || binding
                .name()
                .is_none_or(|name| name.text() != receiver_name)
        {
            return None;
        }
        let ast::Type::PathType(parameter_type) = parameter.ty()? else {
            return None;
        };
        simple_path_name(parameter_type.path()?)
    })
}

fn receiver_type_name(
    root: &SyntaxNode,
    caller: &ast::Fn,
    caller_block: &ast::BlockExpr,
    receiver_name: &str,
    call_start: ra_ap_syntax::TextSize,
) -> Option<String> {
    let local = root
        .descendants()
        .filter_map(ast::LetStmt::cast)
        .filter(|local| {
            local.syntax().text_range().end() <= call_start
                && local
                    .syntax()
                    .ancestors()
                    .find_map(ast::Fn::cast)
                    .is_some_and(|owner| owner.syntax() == caller.syntax())
                && local
                    .syntax()
                    .ancestors()
                    .find_map(ast::BlockExpr::cast)
                    .is_some_and(|block| block.syntax() == caller_block.syntax())
                && local
                    .pat()
                    .and_then(|pattern| ast::IdentPat::cast(pattern.syntax().clone()))
                    .and_then(|pattern| pattern.name())
                    .is_some_and(|binding| binding.text() == receiver_name)
        })
        .max_by_key(|local| local.syntax().text_range().end());
    if let Some(local) = local {
        let ast::Expr::PathExpr(initializer) = local.initializer()? else {
            return None;
        };
        return simple_path_name(initializer.path()?);
    }
    if caller
        .body()
        .is_some_and(|body| body.syntax() == caller_block.syntax())
    {
        return parameter_type_name(caller, receiver_name);
    }
    None
}

fn matching_method(
    root: &SyntaxNode,
    name: &str,
    receiver: Option<&ast::Expr>,
    call: &SyntaxNode,
) -> Option<ast::Fn> {
    let receiver_name = receiver.and_then(|expression| {
        let expression = peel_parens(expression.clone());
        match expression {
            ast::Expr::PathExpr(path) => path
                .path()?
                .as_single_name_ref()
                .map(|name| name.text().to_owned()),
            ast::Expr::RefExpr(reference) => match peel_parens(reference.expr()?) {
                ast::Expr::PathExpr(path) => path
                    .path()?
                    .as_single_name_ref()
                    .map(|name| name.text().to_owned()),
                ast::Expr::ArrayExpr(_)
                | ast::Expr::AsmExpr(_)
                | ast::Expr::AwaitExpr(_)
                | ast::Expr::BecomeExpr(_)
                | ast::Expr::BinExpr(_)
                | ast::Expr::BlockExpr(_)
                | ast::Expr::BreakExpr(_)
                | ast::Expr::CallExpr(_)
                | ast::Expr::CastExpr(_)
                | ast::Expr::CfgPredExpr(_)
                | ast::Expr::ClosureExpr(_)
                | ast::Expr::ContinueExpr(_)
                | ast::Expr::FieldExpr(_)
                | ast::Expr::ForExpr(_)
                | ast::Expr::FormatArgsExpr(_)
                | ast::Expr::IfExpr(_)
                | ast::Expr::IncludeBytesExpr(_)
                | ast::Expr::IndexExpr(_)
                | ast::Expr::LetExpr(_)
                | ast::Expr::Literal(_)
                | ast::Expr::LoopExpr(_)
                | ast::Expr::MacroExpr(_)
                | ast::Expr::MatchExpr(_)
                | ast::Expr::MethodCallExpr(_)
                | ast::Expr::OffsetOfExpr(_)
                | ast::Expr::ParenExpr(_)
                | ast::Expr::PrefixExpr(_)
                | ast::Expr::RangeExpr(_)
                | ast::Expr::RecordExpr(_)
                | ast::Expr::RefExpr(_)
                | ast::Expr::ReturnExpr(_)
                | ast::Expr::TryExpr(_)
                | ast::Expr::TupleExpr(_)
                | ast::Expr::UnderscoreExpr(_)
                | ast::Expr::WhileExpr(_)
                | ast::Expr::YeetExpr(_)
                | ast::Expr::YieldExpr(_) => None,
            },
            ast::Expr::ArrayExpr(_)
            | ast::Expr::AsmExpr(_)
            | ast::Expr::AwaitExpr(_)
            | ast::Expr::BecomeExpr(_)
            | ast::Expr::BinExpr(_)
            | ast::Expr::BlockExpr(_)
            | ast::Expr::BreakExpr(_)
            | ast::Expr::CallExpr(_)
            | ast::Expr::CastExpr(_)
            | ast::Expr::CfgPredExpr(_)
            | ast::Expr::ClosureExpr(_)
            | ast::Expr::ContinueExpr(_)
            | ast::Expr::FieldExpr(_)
            | ast::Expr::ForExpr(_)
            | ast::Expr::FormatArgsExpr(_)
            | ast::Expr::IfExpr(_)
            | ast::Expr::IncludeBytesExpr(_)
            | ast::Expr::IndexExpr(_)
            | ast::Expr::LetExpr(_)
            | ast::Expr::Literal(_)
            | ast::Expr::LoopExpr(_)
            | ast::Expr::MacroExpr(_)
            | ast::Expr::MatchExpr(_)
            | ast::Expr::MethodCallExpr(_)
            | ast::Expr::OffsetOfExpr(_)
            | ast::Expr::ParenExpr(_)
            | ast::Expr::PrefixExpr(_)
            | ast::Expr::RangeExpr(_)
            | ast::Expr::RecordExpr(_)
            | ast::Expr::ReturnExpr(_)
            | ast::Expr::TryExpr(_)
            | ast::Expr::TupleExpr(_)
            | ast::Expr::UnderscoreExpr(_)
            | ast::Expr::WhileExpr(_)
            | ast::Expr::YeetExpr(_)
            | ast::Expr::YieldExpr(_) => None,
        }
    })?;
    let caller = call.ancestors().find_map(ast::Fn::cast)?;
    let caller_block = call.ancestors().find_map(ast::BlockExpr::cast)?;
    let call_start = call.text_range().start();
    let mut methods = root
        .descendants()
        .filter_map(ast::Fn::cast)
        .filter(|function| {
            function
                .name()
                .is_some_and(|candidate| candidate.text() == name)
                && function
                    .param_list()
                    .is_some_and(|list| list.self_param().is_some())
                && function
                    .syntax()
                    .ancestors()
                    .find_map(ast::Impl::cast)
                    .is_some_and(|implementation| {
                        let Some(self_type) = implementation.self_ty() else {
                            return false;
                        };
                        let Some(local_type) = receiver_type_name(
                            root,
                            &caller,
                            &caller_block,
                            &receiver_name,
                            call_start,
                        ) else {
                            return false;
                        };
                        self_type.syntax().text().to_string() == local_type
                    })
        });
    let function = methods.next()?;
    methods.next().is_none().then_some(function)
}

#[path = "tests/unnecessary_mut_passed.rs"]
#[cfg(test)]
mod tests;
