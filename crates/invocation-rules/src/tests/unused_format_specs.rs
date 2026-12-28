use crate::{unused_format_specs::LINT, written};

#[test]
fn distinguishes_literal_width_and_other_options() {
    let shape = |text| {
        written(text)
            .and_then(|invocation| invocation.written)
            .and_then(|call| {
                call.checks
                    .into_iter()
                    .find(|check| check.lint.name == LINT.name)
                    .map(|check| check.evidence.is_some())
            })
    };
    assert_eq!(shape(r#"println!("{:#03X}", 1)"#), Some(false));
    assert_eq!(shape(r#"println!("{:#04X}", 1)"#), Some(true));
    assert_eq!(shape(r#"println!("{:.*}", 2, args)"#), Some(true));
    assert_eq!(shape(r#"println!("{:?}", args)"#), None);
    assert_eq!(shape(r#"println!("{:x?}", args)"#), Some(true));
}
