use whippy_levels::{Level, Lint};

pub static LINT: Lint<'static> = Lint {
    name: "clippy::missing_transmute_annotations",
    groups: &["clippy::all", "clippy::default", "clippy::suspicious"],
    default: Level::Warn,
};

pub const MESSAGE: &str = "standard transmute omits explicit source and destination type arguments";

use ra_ap_syntax::{AstNode, SyntaxNode, ast, ast::HasArgList};
use whippy_evidence::PointerCheck;
use crate::pointer_site::{Site, call_name};

#[must_use]
pub fn lower(node: &SyntaxNode) -> Option<Site> {
    let call = ast::CallExpr::cast(node.clone())?;
    let ast::Expr::PathExpr(path) = call.expr()? else {
        return None;
    };
    let report = path.path()?.segment()?.syntax().clone();
    let mut arguments = call.arg_list()?.args();
    (call_name(&call)?.text() == "transmute"
        && arguments.next().is_some()
        && arguments.next().is_none()
        && !has_destination(node))
    .then(|| {
        Site::new(
            node,
            &report,
            PointerCheck::MissingTransmuteAnnotations,
            &LINT,
            MESSAGE,
        )
    })
}

// Follow only transparent wrappers. An outer typed binding says nothing about
// a transmute passed as an argument to another function.
fn has_destination(node: &SyntaxNode) -> bool {
    for ancestor in node.ancestors().skip(1) {
        if let Some(local) = ast::LetStmt::cast(ancestor.clone()) {
            return local
                .ty()
                .is_some_and(|ty| !matches!(ty, ast::Type::InferType(_)));
        }
        if ast::Fn::can_cast(ancestor.kind())
            || ast::Const::can_cast(ancestor.kind())
            || ast::Static::can_cast(ancestor.kind())
            || ast::ClosureExpr::can_cast(ancestor.kind())
        {
            return true;
        }
        if ast::StmtList::cast(ancestor.clone())
            .is_some_and(|list| list.statements().next().is_some())
        {
            return false;
        }
        if !ast::StmtList::can_cast(ancestor.kind())
            && !ast::BlockExpr::can_cast(ancestor.kind())
            && !ast::ParenExpr::can_cast(ancestor.kind())
        {
            return false;
        }
    }
    false
}

#[path = "tests/missing_transmute_annotations.rs"]
#[cfg(test)]
mod tests;
