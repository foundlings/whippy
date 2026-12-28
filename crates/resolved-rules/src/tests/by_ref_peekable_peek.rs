use crate::{by_ref_peekable_peek, iterator_steps::control};

#[test]
fn standard_by_ref_peek_chain_is_selected() {
    control(
        by_ref_peekable_peek::lower,
        "fn f(iter: &mut std::slice::Iter<'_, u8>) { let _ = iter.by_ref().peekable().peek(); }",
        Some("iter.by_ref().peekable().peek()"),
    );
}

#[test]
fn missing_by_ref_is_left_alone() {
    control(
        by_ref_peekable_peek::lower,
        "fn f(iter: std::slice::Iter<'_, u8>) { let _ = iter.peekable().peek(); }",
        None,
    );
}
