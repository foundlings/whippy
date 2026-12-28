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
        "fn example() { Ok(value).map(callback); }",
        "fn example() { Ok(value).map(|value| value + 1); }",
        "Ok",
        Want::StandardItem(StandardItem::ResultOk),
    );
}
