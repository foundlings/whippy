use crate::{iterator_map_site::method_control, manual_try_fold};

#[test]
fn fold_with_try_output() {
    method_control(
        manual_try_fold::lower,
        "values.iter().fold(Ok(()), |_, value| if *value > 0 { Err(()) } else { Ok(()) })",
        Some("fold"),
    );
    method_control(
        manual_try_fold::lower,
        "values.iter().fold(0, |total, value| total + value)",
        Some("fold"),
    );
}
