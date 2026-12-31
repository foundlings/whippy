use ra_ap_syntax::{AstNode, ast, ast::HasArgList, ast::HasName};
use whippy_evidence::{ImplementationCheck, StringFact, Want};

use crate::format_calls::{Check, Format, question};

pub static LINT: whippy_levels::Lint<'static> = whippy_levels::Lint {
    name: "clippy::recursive_format_impl",
    groups: &["clippy::all", "clippy::default", "clippy::correctness"],
    default: whippy_levels::Level::Deny,
};

pub(crate) fn checks<'a>(
    call: &ast::MacroCall,
    format: &'a Format<'_>,
) -> impl Iterator<Item = Check> + 'a {
    let implementation = call
        .syntax()
        .ancestors()
        .find_map(ast::Fn::cast)
        .filter(|function| function.name().is_some_and(|name| name.text() == "fmt"))
        .and_then(|function| function.syntax().ancestors().find_map(ast::Impl::cast));
    let implementation_trait = implementation.as_ref().and_then(|implementation| {
        implementation
            .trait_()
            .map(|trait_| trait_.syntax().text().to_string())
            .and_then(|path| path.rsplit("::").next().map(str::to_owned))
    });
    format.formatting_arguments().filter_map(move |(formatting, expression)| {
        let implementation = implementation.as_ref()?;
        let implementation_trait = implementation_trait.as_deref()?;
        let trait_name = match formatting {
            whippy_evidence::FormattingTrait::Display => "Display",
            whippy_evidence::FormattingTrait::Debug => "Debug",
        };
        if implementation_trait != trait_name {
            return None;
        }
        if is_self(expression.clone()) {
            return Some(Check {
                lint: &LINT,
                message: match formatting {
                    whippy_evidence::FormattingTrait::Display => "using `self` as `Display` in `impl Display` will cause infinite recursion",
                    whippy_evidence::FormattingTrait::Debug => "using `self` as `Debug` in `impl Debug` will cause infinite recursion",
                },
                range: format.range,
                evidence: Some(question(
                    implementation.syntax().text_range(),
                    Want::TraitImplementation(ImplementationCheck::FormattingTrait(formatting)),
                )),
            });
        }
        let ast::Expr::MethodCallExpr(method) = expression else {
            return None;
        };
        if formatting != whippy_evidence::FormattingTrait::Display
            || method.name_ref()?.text() != "to_string"
            || method.arg_list()?.args().next().is_some()
            || method.receiver()?.syntax().text() != "self"
        {
            return None;
        }
        Some(Check {
            lint: &LINT,
            message: "using `self.to_string` in a Display implementation will cause infinite recursion",
            range: format.source(method.syntax().text_range())?,
            evidence: Some(question(
                format.source(method.syntax().text_range())?,
                Want::StringFact(StringFact::DisplayToString),
            )),
        })
    })
}

#[derive(Clone, Copy)]
enum SelfOperator {
    Borrow,
    Dereference,
}

fn is_self(mut expression: ast::Expr) -> bool {
    let mut operators = Vec::new();
    loop {
        #[expect(
            clippy::wildcard_enum_match_arm,
            reason = "Only transparent wrappers can refer directly to self"
        )]
        match expression {
            ast::Expr::ParenExpr(parentheses) => {
                let Some(inner) = parentheses.expr() else {
                    return false;
                };
                expression = inner;
            },
            ast::Expr::RefExpr(reference) => {
                let Some(inner) = reference.expr() else {
                    return false;
                };
                operators.push(SelfOperator::Borrow);
                expression = inner;
            },
            ast::Expr::PrefixExpr(prefix) if prefix.op_kind() == Some(ast::UnaryOp::Deref) => {
                let Some(inner) = prefix.expr() else {
                    return false;
                };
                operators.push(SelfOperator::Dereference);
                expression = inner;
            },
            ast::Expr::PathExpr(path) => {
                let is_self = path
                    .path()
                    .and_then(|path| path.segment())
                    .and_then(|segment| segment.name_ref())
                    .is_some_and(|name| name.text() == "self");
                if !is_self {
                    return false;
                }
                let mut references = 1usize;
                for operator in operators.into_iter().rev() {
                    match operator {
                        SelfOperator::Borrow => {
                            let Some(next) = references.checked_add(1) else {
                                return false;
                            };
                            references = next;
                        },
                        SelfOperator::Dereference => {
                            let Some(next) = references.checked_sub(1) else {
                                return false;
                            };
                            references = next;
                        },
                    }
                }
                return true;
            },
            _ => return false,
        }
    }
}

#[cfg(test)]
#[path = "tests/recursive_format_impl.rs"]
mod tests;
