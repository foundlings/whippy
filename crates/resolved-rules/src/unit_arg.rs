use std::{
    cell::OnceCell,
    collections::{HashSet, HashMap},
};
use ra_ap_syntax::{
    AstNode, SyntaxNode, TextRange, ast,
    ast::{HasArgList, HasAttrs, HasName},
};
use whippy_candidate::Candidate;
use whippy_evidence::{Answer, Ask, Facts, Span, Want};
use whippy_levels::{Level, Lint};

pub static LINT: Lint<'static> = Lint {
    name: "clippy::unit_arg",
    groups: &["clippy::complexity", "clippy::default"],
    default: Level::Warn,
};
/// File-local pruning for arguments of the form `consume(value())`.
/// Only ordinary free functions with an unconditional literal tail qualify.
/// Scope checks are memoized for repeated calls in one function.
#[derive(Default)]
pub struct LiteralResults {
    names: OnceCell<HashSet<String>>,
    scopes: HashMap<TextRange, bool>,
}

impl LiteralResults {
    fn proven(&mut self, outer: &SyntaxNode, expression: &ast::Expr) -> Option<()> {
        let ast::Expr::CallExpr(call) = expression else {
            return None;
        };
        let ast::Expr::PathExpr(path) = call.expr()? else {
            return None;
        };
        let name = path.path()?.as_single_name_ref()?;
        // A call in a nested scope, closure or match arm can resolve differently.
        let mut parent = outer.parent()?;
        if ast::ExprStmt::can_cast(parent.kind()) {
            parent = parent.parent()?;
        }
        let list = ast::StmtList::cast(parent)?;
        let function = ast::Fn::cast(list.syntax().parent()?.parent()?)?;
        let root = ast::SourceFile::cast(function.syntax().parent()?)?;
        let unshadowed = self.scopes.entry(list.syntax().text_range()).or_insert_with(|| {
            function.param_list().is_some_and(|params| {
                params.self_param().is_none() && params.params().next().is_none()
            }) && function.attrs().next().is_none()
                && list.statements().all(|statement| matches!(
                    statement, ast::Stmt::ExprStmt(statement)
                        if matches!(statement.expr(), Some(ast::Expr::CallExpr(_) | ast::Expr::MethodCallExpr(_)))
                ))
        });
        if !*unshadowed {
            return None;
        }
        let names = self.names.get_or_init(|| {
            root.syntax()
                .children()
                .filter_map(ast::Fn::cast)
                .filter(|item| item.attrs().next().is_none())
                .filter_map(|item| {
                    let body = item.body()?.stmt_list()?;
                    (body.statements().next().is_none()
                        && matches!(body.tail_expr(), Some(ast::Expr::Literal(_))))
                    .then(|| item.name().map(|name| name.text().to_string()))?
                })
                .collect()
        });
        names.contains(name.text()).then_some(())
    }
}

pub struct Site {
    pub range: TextRange,
    value: TextRange,
}
impl Site {
    #[must_use]
    pub fn lower(node: &SyntaxNode, values: &mut LiteralResults) -> Vec<Self> {
        let arguments = if let Some(call) = ast::CallExpr::cast(node.clone()) {
            call.arg_list()
                .into_iter()
                .flat_map(|list| list.args())
                .collect::<Vec<_>>()
        } else if let Some(call) = ast::MethodCallExpr::cast(node.clone()) {
            call.arg_list()
                .into_iter()
                .flat_map(|list| list.args())
                .collect::<Vec<_>>()
        } else {
            return Vec::new();
        };
        arguments
            .into_iter()
            .filter_map(|argument| {
                if argument.syntax().text() == "()"
                    || matches!(
                        argument,
                        ast::Expr::Literal(_) | ast::Expr::PathExpr(_) | ast::Expr::TryExpr(_)
                    )
                    || values.proven(node, &argument).is_some()
                {
                    return None;
                }
                Some(Self {
                    range: node.text_range(),
                    value: argument.syntax().text_range(),
                })
            })
            .collect()
    }
    #[must_use]
    pub fn ask(&self) -> Ask {
        Ask {
            span: Span {
                start: self.value.start().into(),
                end: self.value.end().into(),
            },
            want: Want::Unit,
        }
    }
    #[must_use]
    pub fn check(&self, facts: &Facts) -> Option<Candidate> {
        (facts.answer(self.ask().span, Want::Unit) == Some(&Answer::Holds(true))).then_some(
            Candidate {
                lint: &LINT,
                range: self.range,
                message: "passing a unit value to a function",
            },
        )
    }
}
#[cfg(test)]
#[path = "tests/unit_arg.rs"]
mod tests;
