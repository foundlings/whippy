use super::check;
use crate::float_literal::{Precision, Rounded, Spelling};

#[test]
fn checks_representable_integers_at_each_boundary() -> Result<(), std::num::ParseFloatError> {
    let loses_value = |text, width| {
        let spelling = Spelling::new(text);
        Rounded::read(&spelling, width)
            .map(|rounded| rounded.is_some_and(|rounded| check(&spelling, &rounded)))
    };
    assert!(loses_value("16777217.", Precision::Single)?);
    assert!(!loses_value("16777218.000", Precision::Single)?);
    assert!(!loses_value("16777217", Precision::Double)?);
    assert!(loses_value("9007199254740993.0", Precision::Double)?);
    assert!(!loses_value("9007199254740994.", Precision::Double)?);
    assert!(!loses_value("16777217e0", Precision::Single)?);
    assert!(!loses_value("0.1", Precision::Double)?);
    Ok(())
}
