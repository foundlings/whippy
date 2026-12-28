use ra_ap_syntax::{AstNode, ast};
use whippy_candidate::Candidate;
use whippy_levels::{Level, Lint};

pub static LINT: Lint<'static> = Lint {
    name: "clippy::manual_memcpy",
    groups: &["clippy::all", "clippy::default", "clippy::perf"],
    default: Level::Warn,
};

pub fn check(node: &ra_ap_syntax::SyntaxNode) -> Option<Candidate> {
    let loop_expr = ast::ForExpr::cast(node.clone())?;
    let pattern = loop_expr.pat()?.syntax().text().to_string();
    let iterable = loop_expr
        .syntax()
        .children()
        .filter_map(ast::Expr::cast)
        .next()?
        .syntax()
        .text()
        .to_string();
    let range_collection = iterable
        .strip_prefix("0..")
        .and_then(|range| range.strip_suffix(".len()"))?;
    let body = loop_expr
        .syntax()
        .children()
        .filter_map(ast::BlockExpr::cast)
        .next()?;
    let body_text = body.syntax().text().to_string();
    if ["break", "continue", "return"]
        .iter()
        .any(|control| body_text.contains(control))
    {
        return None;
    }
    let indexed = format!("[{pattern}]");
    let copies = body
        .syntax()
        .descendants()
        .filter_map(ast::BinExpr::cast)
        .any(|assignment| {
            if !assignment
                .op_token()
                .is_some_and(|token| token.text() == "=")
            {
                return false;
            }
            let Some(left) = assignment
                .lhs()
                .map(|expression| expression.syntax().text().to_string())
            else {
                return false;
            };
            let Some(right) = assignment
                .rhs()
                .map(|expression| expression.syntax().text().to_string())
            else {
                return false;
            };
            let Some(left_base) = left.strip_suffix(&indexed).map(str::trim) else {
                return false;
            };
            let Some(right_base) = right.strip_suffix(&indexed).map(str::trim) else {
                return false;
            };
            left_base != right_base
                && (left_base == range_collection || right_base == range_collection)
        });
    let function_text = loop_expr
        .syntax()
        .ancestors()
        .find_map(ast::Fn::cast)
        .map(|function| function.syntax().text().to_string())
        .unwrap_or_default();
    let uses_vec_deque = [range_collection, "src", "dst"].iter().any(|name| {
        function_text.contains(&format!("{name}: VecDeque"))
            || function_text.contains(&format!("{name} = std::collections::VecDeque"))
            || function_text.contains(&format!("{name} = VecDeque"))
    });
    (copies && !uses_vec_deque).then_some(Candidate {
        lint: &LINT,
        range: loop_expr.syntax().text_range(),
        message: "it looks like you're manually copying between slices",
    })
}

#[cfg(test)]
#[path = "tests/manual_memcpy.rs"]
mod tests;
