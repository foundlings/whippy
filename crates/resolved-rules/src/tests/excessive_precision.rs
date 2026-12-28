use super::check;
use crate::float_literal::{Precision, Rounded, Spelling};

#[test]
fn compares_written_precision_at_the_inferred_width() -> Result<(), std::num::ParseFloatError> {
    let excessive = |text, width| {
        let spelling = Spelling::new(text);
        Rounded::read(&spelling, width)
            .map(|rounded| rounded.is_some_and(|rounded| check(&spelling, &rounded, width)))
    };
    assert!(excessive("1.0000009", Precision::Single)?);
    assert!(!excessive("1.0000008", Precision::Single)?);
    assert!(!excessive("1.0000009", Precision::Double)?);
    assert!(excessive("1.234567890123456789e-20", Precision::Double)?);
    assert!(!excessive("1.23456789012345e-20", Precision::Double)?);
    assert!(!excessive("1.000000000000000000", Precision::Double)?);
    Ok(())
}
