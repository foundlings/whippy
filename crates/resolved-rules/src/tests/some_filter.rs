use super::lower;
use crate::option_transform::control;
use ra_ap_syntax::{AstNode, ast};
use whippy_evidence::{StandardItem, Want};

#[test]
fn written_shape_requires_resolution() {
    control(
        |node| {
            ast::MethodCallExpr::cast(node.clone())
                .into_iter()
                .flat_map(|call| lower(&call))
                .collect()
        },
        "fn example() { Some(value).filter(|_unused| enabled); }",
        "fn example() { Some(value).filter(|_used| *_used > 0); }",
        "Some",
        Want::StandardItem(StandardItem::OptionSome),
    );
}
