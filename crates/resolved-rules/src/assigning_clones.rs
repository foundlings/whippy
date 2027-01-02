use crate::{ask, code_range};
use ra_ap_syntax::{
    AstNode, SyntaxNode,
    ast::{self, BinaryOp, HasArgList, HasAttrs, HasName},
};
use whippy_candidate::Candidate;
use whippy_evidence::{Ask, Facts, Want};
use whippy_levels::{Level, Lint};

pub static LINT: Lint<'static> = Lint {
    name: "clippy::assigning_clones",
    groups: &["clippy::pedantic"],
    default: Level::Allow,
};

#[derive(Clone, Copy)]
pub struct Site {
    pub range: ra_ap_syntax::TextRange,
}

impl Site {
    #[must_use]
    pub fn lower(node: &SyntaxNode) -> Option<Self> {
        let assignment = ast::BinExpr::cast(node.clone())?;
        if !matches!(
            assignment.op_kind(),
            Some(BinaryOp::Assignment { op: None })
        ) {
            return None;
        }
        let lhs = crate::ownership_site::ungroup(assignment.lhs()?)?;
        if !assignable_local(&lhs) {
            return None;
        }
        let rhs = crate::ownership_site::ungroup(assignment.rhs()?)?;
        if !clone_call(&rhs)
            || rhs
                .syntax()
                .descendants()
                .any(|child| ast::MacroCall::can_cast(child.kind()))
            || in_test_function(node)
            || recursive_clone_implementation(node)
        {
            return None;
        }
        Some(Self {
            range: code_range(assignment.syntax()),
        })
    }

    #[must_use]
    pub fn question(self) -> Ask {
        ask(self.range, Want::AssigningClone)
    }

    #[must_use]
    pub fn check(self, facts: &Facts) -> Option<Candidate> {
        facts
            .holds(self.question().span, Want::AssigningClone)
            .then_some(Candidate {
                lint: &LINT,
                range: self.range,
                message: "assigning the result of `Clone::clone()` may be inefficient",
            })
    }
}

fn assignable_local(expression: &ast::Expr) -> bool {
    match expression {
        ast::Expr::PathExpr(_) => true,
        ast::Expr::PrefixExpr(prefix) if prefix.op_kind() == Some(ast::UnaryOp::Deref) => prefix
            .expr()
            .and_then(crate::ownership_site::ungroup)
            .is_some_and(|inner| matches!(inner, ast::Expr::PathExpr(_))),
        _ => false,
    }
}

fn clone_call(expression: &ast::Expr) -> bool {
    match expression {
        ast::Expr::MethodCallExpr(call) => {
            call.name_ref().is_some_and(|name| name.text() == "clone")
                && call
                    .arg_list()
                    .is_some_and(|args| args.args().next().is_none())
        },
        ast::Expr::CallExpr(call) => {
            let has_one_argument = call.arg_list().is_some_and(|args| {
                let mut expressions = args.args();
                expressions.next().is_some() && expressions.next().is_none()
            });
            has_one_argument
                && matches!(call.expr(), Some(ast::Expr::PathExpr(path))
                if path.path().is_some_and(|path| {
                    path.segments().last().and_then(|segment| segment.name_ref())
                        .is_some_and(|name| name.text() == "clone")
                }))
        },
        _ => false,
    }
}

fn in_test_function(node: &SyntaxNode) -> bool {
    node.ancestors()
        .filter_map(ast::Fn::cast)
        .flat_map(|function| function.attrs())
        .filter_map(|attribute| attribute.meta())
        .any(|meta| {
            let text = meta.syntax().text().to_string();
            let path = text.split_once('(').map_or(text.as_str(), |(path, _)| path);
            let name = path.rsplit_once("::").map_or(path, |(_, name)| name);
            matches!(name.trim(), "test" | "bench")
        })
}

fn recursive_clone_implementation(node: &SyntaxNode) -> bool {
    let Some(function) = node.ancestors().find_map(ast::Fn::cast) else {
        return false;
    };
    if !function
        .name()
        .is_some_and(|name| matches!(name.text(), "clone" | "clone_from"))
    {
        return false;
    }
    function
        .syntax()
        .ancestors()
        .find_map(ast::Impl::cast)
        .and_then(|implementation| implementation.trait_())
        .and_then(|ty| ast::PathType::cast(ty.syntax().clone()))
        .and_then(|ty| ty.path())
        .and_then(|path| path.segment())
        .and_then(|segment| segment.name_ref())
        .is_some_and(|name| name.text() == "Clone")
}

#[cfg(test)]
#[path = "tests/assigning_clones.rs"]
mod tests;

#[derive(Clone, Copy)]
enum FormatOperation {
    Clone,
    ToOwned,
}

/// An assignment of a cloned formatted string eligible for in-place reuse.
#[derive(Clone)]
pub struct FormatSite {
    pub range: ra_ap_syntax::TextRange,
    replacement: String,
    operation: FormatOperation,
}

impl FormatSite {
    #[must_use]
    pub fn lower(node: &SyntaxNode) -> Option<Self> {
        let assignment = ast::BinExpr::cast(node.clone())?;
        if !matches!(
            assignment.op_kind(),
            Some(BinaryOp::Assignment { op: None })
        ) {
            return None;
        }
        let lhs = crate::ownership_site::ungroup(assignment.lhs()?)?;
        let ast::Expr::PathExpr(destination) = &lhs else {
            return None;
        };
        let destination = destination.syntax().text().to_string();
        let rhs = crate::ownership_site::ungroup(assignment.rhs()?)?;
        let (operation, replacement) = match rhs {
            ast::Expr::MethodCallExpr(call)
                if call
                    .arg_list()
                    .is_some_and(|args| args.args().next().is_none()) =>
            {
                let method = call.name_ref()?;
                let receiver = crate::ownership_site::ungroup(call.receiver()?)?;
                if !format_macro(&receiver) {
                    return None;
                }
                match method.text() {
                    "clone" => (
                        FormatOperation::Clone,
                        format!("{destination}.clone_from(&{})", receiver.syntax().text()),
                    ),
                    "to_owned" => (
                        FormatOperation::ToOwned,
                        format!(
                            "{}.clone_into(&mut {destination})",
                            receiver.syntax().text()
                        ),
                    ),
                    _ => return None,
                }
            },
            ast::Expr::CallExpr(call) => {
                let mut args = call.arg_list()?.args();
                let argument = args.next()?;
                if args.next().is_some() {
                    return None;
                }
                let argument = crate::ownership_site::ungroup(argument)?;
                let argument = match argument {
                    ast::Expr::RefExpr(reference) => {
                        crate::ownership_site::ungroup(reference.expr()?)?
                    },
                    expression => expression,
                };
                if !format_macro(&argument) {
                    return None;
                }
                let callee = call.expr()?;
                let ast::Expr::PathExpr(path) = callee else {
                    return None;
                };
                let name = path.path()?.segment()?.name_ref()?;
                match name.text() {
                    "clone" => (
                        FormatOperation::Clone,
                        format!(
                            "Clone::clone_from(&mut {destination}, &{})",
                            argument.syntax().text()
                        ),
                    ),
                    "to_owned" => (
                        FormatOperation::ToOwned,
                        format!(
                            "ToOwned::clone_into(&{}, &mut {destination})",
                            argument.syntax().text()
                        ),
                    ),
                    _ => return None,
                }
            },
            _ => return None,
        };
        if in_test_function(node) || recursive_clone_implementation(node) {
            return None;
        }
        Some(Self {
            range: code_range(assignment.syntax()),
            replacement,
            operation,
        })
    }

    #[must_use]
    pub fn question(&self) -> Ask {
        ask(self.range, Want::FormatClone)
    }

    #[must_use]
    pub fn check(&self, facts: &Facts) -> Option<(Candidate, crate::SourceEdit)> {
        facts
            .holds(self.question().span, Want::FormatClone)
            .then(|| {
                (
                    Candidate {
                        lint: &LINT,
                        range: self.range,
                        message: if matches!(self.operation, FormatOperation::Clone) {
                            "assigning the result of `Clone::clone()` may be inefficient"
                        } else {
                            "assigning the result of `ToOwned::to_owned()` may be inefficient"
                        },
                    },
                    crate::SourceEdit {
                        range: self.range,
                        replacement: self.replacement.clone(),
                    },
                )
            })
    }
}

fn format_macro(expression: &ast::Expr) -> bool {
    matches!(expression, ast::Expr::MacroExpr(macro_expr)
        if macro_expr.macro_call().is_some_and(|call|
            call.path().is_some_and(|path|
                path.segments().last().and_then(|segment| segment.name_ref())
                    .is_some_and(|name| name.text() == "format"))))
}

/// A boxed payload assignment eligible for `clone_from` after worker resolution.
#[derive(Clone)]
pub struct BoxedSite {
    pub range: ra_ap_syntax::TextRange,
    replacement: String,
}

impl BoxedSite {
    #[must_use]
    pub fn lower(node: &SyntaxNode) -> Option<Self> {
        let assignment = ast::BinExpr::cast(node.clone())?;
        if !matches!(
            assignment.op_kind(),
            Some(BinaryOp::Assignment { op: None })
        ) {
            return None;
        }
        let lhs = crate::ownership_site::ungroup(assignment.lhs()?)?;
        let ast::Expr::PrefixExpr(deref) = lhs else {
            return None;
        };
        if deref.op_kind() != Some(ast::UnaryOp::Deref)
            || !matches!(
                crate::ownership_site::ungroup(deref.expr()?)?,
                ast::Expr::PathExpr(_)
            )
        {
            return None;
        }
        let rhs = crate::ownership_site::ungroup(assignment.rhs()?)?;
        if !clone_call(&rhs)
            || rhs
                .syntax()
                .descendants()
                .any(|child| ast::MacroCall::can_cast(child.kind()))
            || in_test_function(node)
            || recursive_clone_implementation(node)
        {
            return None;
        }
        let target = match crate::ownership_site::ungroup(deref.expr()?)? {
            ast::Expr::PathExpr(path) => path.syntax().text().to_string(),
            _ => return None,
        };
        let replacement = match rhs {
            ast::Expr::MethodCallExpr(call) => format!(
                "(*{target}).clone_from(&{})",
                call.receiver()?.syntax().text()
            ),
            ast::Expr::CallExpr(call) => {
                let mut args = call.arg_list()?.args();
                let value = args.next()?;
                if args.next().is_some() {
                    return None;
                }
                format!(
                    "Clone::clone_from(&mut *{target}, {})",
                    value.syntax().text()
                )
            },
            _ => return None,
        };
        Some(Self {
            range: code_range(assignment.syntax()),
            replacement,
        })
    }

    #[must_use]
    pub fn question(&self) -> Ask {
        ask(self.range, Want::BoxedClone)
    }

    #[must_use]
    pub fn check(&self, facts: &Facts) -> Option<(Candidate, crate::SourceEdit)> {
        if !facts.holds(self.question().span, Want::BoxedClone) {
            return None;
        }
        let replacement = self.replacement.clone();
        Some((
            Candidate {
                lint: &LINT,
                range: self.range,
                message: "assigning the result of `Clone::clone()` may be inefficient",
            },
            crate::SourceEdit {
                range: self.range,
                replacement,
            },
        ))
    }
}
