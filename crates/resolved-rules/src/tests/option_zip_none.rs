use super::lower;
use crate::option_transform::control;
use whippy_evidence::{StandardItem, Want};

#[test]
fn written_shape_requires_resolution() {
    control(
        |node| lower(node).into_iter().collect(),
        "fn example() { Option::zip(None::<u32>, value); }",
        "fn example() { Some(2).zip(Some(1)); }",
        "Option",
        Want::StandardItem(StandardItem::OptionNone),
    );
}
