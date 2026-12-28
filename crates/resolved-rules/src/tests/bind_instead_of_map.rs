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
        "fn example() { value.and_then(|v| if flag { Some(v) } else { Some(0) }); }",
        "fn example() { value.and_then(|v| Some(transform(v)?)); }",
        "value",
        Want::StandardItem(StandardItem::OptionSome),
    );
}
