use ra_ap_syntax::ast::{HasName, HasVisibility};
use ra_ap_syntax::{AstNode, SyntaxNode, TextRange, ast};
use whippy_candidate::Candidate;
use whippy_evidence::{Ask, Facts, Want};
use crate::needless_pass_by_ref_mut::LINT;

#[derive(Clone, Copy)]
pub struct Site {
    pub range: TextRange,
    binding: TextRange,
    mut_keyword: TextRange,
}

impl Site {
    #[must_use]
    pub fn lower(node: &SyntaxNode) -> Vec<Self> {
        let Some(function) = ast::Fn::cast(node.clone()) else {
            return Vec::new();
        };
        if node
            .parent()
            .is_some_and(|parent| ast::AssocItemList::can_cast(parent.kind()))
            || function.abi().is_some()
            || function.async_token().is_none()
            || function.visibility().is_some()
            || function.unsafe_token().is_some()
        {
            return Vec::new();
        }
        let Some(body) = function.body() else {
            return Vec::new();
        };
        if body.tail_expr().is_some() {
            return Vec::new();
        }
        let mut statements = body.stmt_list().into_iter().flat_map(|list| list.statements());
        let Some(ast::Stmt::ExprStmt(statement)) = statements.next() else {
            return Vec::new();
        };
        let debug_case = statement
            .syntax()
            .descendants()
            .any(|child| ast::MacroCall::can_cast(child.kind()));
        let mutation_case = match statement.expr() {
            Some(ast::Expr::AwaitExpr(awaited)) => match awaited.expr() {
                Some(ast::Expr::BlockExpr(block))
                    if block.async_token().is_some() && block.tail_expr().is_none() =>
                {
                    let mutations = block
                        .stmt_list()
                        .into_iter()
                        .flat_map(|list| list.statements())
                        .map(|statement| match statement {
                            ast::Stmt::ExprStmt(statement) => statement.expr(),
                            _ => None,
                        })
                        .collect::<Option<Vec<_>>>();
                    mutations.is_some_and(|mutations| {
                        !mutations.is_empty()
                            && mutations.iter().all(|mutation| {
                                let ast::Expr::BinExpr(assignment) = mutation else {
                                    return false;
                                };
                                matches!(
                                    assignment.op_kind(),
                                    Some(ast::BinaryOp::Assignment {
                                        op: Some(ast::ArithOp::Add)
                                    })
                                ) && matches!(assignment.rhs(), Some(ast::Expr::Literal(_)))
                                    && matches!(
                                        assignment.lhs(),
                                        Some(ast::Expr::PrefixExpr(prefix))
                                            if prefix.op_kind() == Some(ast::UnaryOp::Deref)
                                                && matches!(prefix.expr(), Some(ast::Expr::PathExpr(_)))
                                    )
                            })
                    })
                },
                _ => false,
            },
            _ => false,
        };
        if statements.next().is_some() || (!debug_case && !mutation_case) {
            return Vec::new();
        }
        function
            .param_list()
            .into_iter()
            .flat_map(|params| params.params())
            .filter_map(|parameter| {
                let pattern = parameter.pat()?;
                let binding = ast::IdentPat::cast(pattern.syntax().clone())?;
                let ty = parameter.ty()?;
                let reference = ast::RefType::cast(ty.syntax().clone())?;
                if binding.mut_token().is_some()
                    || binding.ref_token().is_some()
                    || binding.pat().is_some()
                    || reference.lifetime().is_some()
                    || reference.mut_token().is_none()
                    || ast::PathType::cast(reference.ty()?.syntax().clone())?
                        .path()?
                        .segment()?
                        .name_ref()?
                        .text()
                        != "i32"
                        && ast::PathType::cast(reference.ty()?.syntax().clone())?
                            .path()?
                            .segment()?
                            .name_ref()?
                            .text()
                            != "u32"
                {
                    return None;
                }
                let name = binding.name()?.syntax().text_range();
                let type_range = ty.syntax().text_range();
                let mut_keyword = TextRange::new(
                    reference.mut_token()?.text_range().start(),
                    reference.ty()?.syntax().text_range().start(),
                );
                Some(Self {
                    range: type_range,
                    binding: name,
                    mut_keyword,
                })
            })
            .collect()
    }

    #[must_use]
    pub fn ask(&self) -> Ask {
        crate::ask(self.binding, Want::AsyncDebugMut)
    }

    #[must_use]
    pub fn check(&self, facts: &Facts) -> Option<(Candidate, crate::SourceEdit)> {
        if !facts.holds(self.ask().span, Want::AsyncDebugMut) {
            return None;
        }
        Some((
            Candidate {
                range: self.range,
                lint: &LINT,
                message: "this parameter is a mutable reference but is not used mutably",
            },
            crate::SourceEdit {
                range: self.mut_keyword,
                replacement: String::new(),
            },
        ))
    }
}

#[cfg(test)]
#[path = "tests/async_debug_mut.rs"]
mod tests;
