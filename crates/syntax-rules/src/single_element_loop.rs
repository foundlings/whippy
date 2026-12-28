use ra_ap_syntax::{
    AstNode, SyntaxNode,
    ast::{self, ArrayExprKind, HasLoopBody, RangeItem},
};
use whippy_candidate::Candidate;
use whippy_levels::{Level, Lint};
use crate::range_literals::unparen;

pub static LINT: Lint<'static> = Lint {
    name: "clippy::single_element_loop",
    groups: &["clippy::all", "clippy::complexity"],
    default: Level::Warn,
};

fn element(iterable: ast::Expr) -> Option<ast::Expr> {
    let iterable = unparen(iterable)?;
    let array = if let ast::Expr::ArrayExpr(array) = iterable {
        array
    } else if let ast::Expr::RefExpr(reference) = &iterable
        && reference.raw_token().is_none()
    {
        let ast::Expr::ArrayExpr(array) = unparen(reference.expr()?)? else {
            return None;
        };
        array
    } else if let ast::Expr::MethodCallExpr(method) = iterable {
        let name = method.name_ref()?;
        if !matches!(name.text(), "iter" | "iter_mut" | "into_iter") {
            return None;
        }
        let ast::Expr::ArrayExpr(array) = unparen(method.receiver()?)? else {
            return None;
        };
        array
    } else {
        return None;
    };
    let ArrayExprKind::ElementList(mut elements) = array.kind() else {
        return None;
    };
    let element = elements.next()?;
    elements.next().is_none().then_some(element)
}

#[must_use]
pub fn check(node: &SyntaxNode) -> Option<Candidate> {
    if !ast::ForExpr::can_cast(node.kind()) {
        return None;
    }
    let expression = ast::ForExpr::cast(node.clone())?;
    let iterable = expression.iterable()?;
    let iterator_range = iterable.syntax().text_range();
    let element = element(iterable)?;
    let body = expression.loop_body()?;
    let statements = body.stmt_list()?;
    if statements.statements().next().is_none() && statements.tail_expr().is_none() {
        return None;
    }
    let mut walk = body.syntax().preorder();
    while let Some(event) = walk.next() {
        let ra_ap_syntax::WalkEvent::Enter(part) = event else {
            continue;
        };
        if ast::ClosureExpr::can_cast(part.kind()) || ast::Item::can_cast(part.kind()) {
            walk.skip_subtree();
        } else if ast::ForExpr::can_cast(part.kind())
            || ast::LoopExpr::can_cast(part.kind())
            || ast::WhileExpr::can_cast(part.kind())
            || ast::BreakExpr::can_cast(part.kind())
            || ast::ContinueExpr::can_cast(part.kind())
        {
            return None;
        }
    }
    let (range, message) = if matches!(unparen(element)?, ast::Expr::RangeExpr(range) if range.start().is_some())
    {
        (
            iterator_range,
            "this loop iterates over a single range value",
        )
    } else {
        (crate::item_span(node)?, "for loop over a single element")
    };
    Some(Candidate {
        lint: &LINT,
        range,
        message,
    })
}

#[cfg(test)]
#[path = "tests/single_element_loop.rs"]
mod tests;
