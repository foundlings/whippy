use crate::{iterator_steps::control, redundant_iter_cloned};

#[test]
fn standard_filtered_items_are_not_cloned_for_count() {
    control(
        redundant_iter_cloned::lower,
        "fn f(values: Vec<String>) { let _ = values.iter().filter(|item| item.len() > 0).cloned().count(); }",
        Some("values.iter().filter(|item| item.len() > 0).cloned().count()"),
    );
}

#[test]
fn custom_count_and_clone_methods_are_not_selected() {
    control(
        redundant_iter_cloned::lower,
        "struct X; impl X { fn cloned(self) -> Self { self } fn count(self) -> usize { 0 } } fn f(x: X) { let _ = x.cloned().count(); }",
        None,
    );
}
