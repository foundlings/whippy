use crate::{ask, code_range};
use ra_ap_syntax::{
    AstNode, SyntaxNode, TextRange, ast,
    ast::{HasArgList, HasName},
};
use whippy_candidate::Candidate;
use whippy_evidence::{Facts, Want};

pub static LINT: whippy_levels::Lint<'static> = whippy_levels::Lint {
    name: "clippy::field_reassign_with_default",
    groups: &["clippy::style", "clippy::default", "clippy::all"],
    default: whippy_levels::Level::Warn,
};

pub struct Site {
    pub range: TextRange,
    initializer: TextRange,
}

impl Site {
    #[must_use]
    pub fn lower(list: &ast::StmtList) -> Option<Self> {
        let statements = list.statements().collect::<Vec<_>>();
        for pair in statements.windows(2) {
            let [ast::Stmt::LetStmt(local), ast::Stmt::ExprStmt(statement)] = pair else {
                continue;
            };
            let Some(ast::Pat::IdentPat(binding)) = local.pat() else {
                continue;
            };
            let Some(name) = binding.name() else {
                continue;
            };
            let Some(initializer) = local.initializer() else {
                continue;
            };
            let ast::Expr::CallExpr(call) = &initializer else {
                continue;
            };
            let Some(args) = call.arg_list() else {
                continue;
            };
            if args.args().next().is_some() || !is_default_path(&call) {
                continue;
            }
            let Some(assignment) = statement.expr() else {
                continue;
            };
            let ast::Expr::BinExpr(assignment) = assignment else {
                continue;
            };
            if assignment.op_kind() != Some(ast::BinaryOp::Assignment { op: None }) {
                continue;
            }
            let Some(ast::Expr::FieldExpr(field)) = assignment.lhs() else {
                continue;
            };
            let Some(ast::Expr::PathExpr(receiver)) = field.expr() else {
                continue;
            };
            if receiver.path()?.as_single_name_ref()?.text() != name.text() {
                continue;
            }
            return Some(Self {
                range: code_range(assignment.syntax()),
                initializer: initializer.syntax().text_range(),
            });
        }
        None
    }

    #[must_use]
    pub fn ask(&self) -> whippy_evidence::Ask {
        ask(self.initializer, Want::DefaultTraitAccess)
    }

    #[must_use]
    pub fn check(&self, facts: &Facts) -> Option<Candidate> {
        matches!(facts.answer(self.ask().span, Want::DefaultTraitAccess),
            Some(whippy_evidence::Answer::Holds(true)))
        .then_some(Candidate {
            lint: &LINT,
            range: self.range,
            message: "field assignment outside of initializer for an instance created with Default::default()",
        })
    }
}

fn is_default_path(call: &ast::CallExpr) -> bool {
    let Some(ast::Expr::PathExpr(path)) = call.expr() else {
        return false;
    };
    path.path().is_some_and(|path| {
        path.segment()
            .and_then(|segment| segment.name_ref())
            .is_some_and(|name| name.text() == "default")
    })
}

#[must_use]
pub fn collect(node: &SyntaxNode) -> Option<Site> {
    Some(Site::lower(&ast::StmtList::cast(node.clone())?)?)
}

#[cfg(test)]
#[path = "tests/field_reassign_with_default.rs"]
mod tests;
