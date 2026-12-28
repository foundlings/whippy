//! Written items that follow executable statements in the same block.
use ra_ap_syntax::{AstNode, SyntaxNode, ast};
use whippy_candidate::Candidate;
use whippy_levels::{Level, Lint};

pub static LINT: Lint<'static> = Lint {
    name: "clippy::items_after_statements",
    groups: &["clippy::pedantic"],
    default: Level::Allow,
};

pub fn check(node: &SyntaxNode, candidates: &mut Vec<Candidate>) {
    if !ast::StmtList::can_cast(node.kind()) {
        return;
    }
    let Some(block) = ast::StmtList::cast(node.clone()) else {
        return;
    };
    let mut saw_statement = false;
    for statement in block.statements() {
        match statement {
            ast::Stmt::Item(item) => {
                if saw_statement
                    && !matches!(item, ast::Item::MacroRules(_) | ast::Item::MacroCall(_))
                {
                    candidates.extend(crate::item_span(item.syntax()).map(|range| Candidate {
                        lint: &LINT,
                        range,
                        message: "adding items after statements is confusing, since items exist from the start of the scope",
                    }));
                }
            },
            ast::Stmt::ExprStmt(statement) => {
                saw_statement |= !crate::has_cfg_attribute(statement.syntax())
                    && statement.expr().is_some_and(|expr| {
                        !matches!(expr, ast::Expr::MacroExpr(_))
                            && !crate::has_cfg_attribute(expr.syntax())
                    });
            },
            ast::Stmt::LetStmt(binding) => {
                saw_statement |= !crate::has_cfg_attribute(binding.syntax());
            },
        }
    }
}

#[cfg(test)]
#[path = "tests/items_after_statements.rs"]
mod tests;
