use super::check;
use crate::float_literal::{Precision, Spelling};
use ra_ap_syntax::TextRange;

#[test]
fn distinguishes_rounded_and_truncated_constants_from_nearby_decimals()
-> Result<(), std::num::ParseFloatError> {
    let read = |text, width| {
        check(
            &Spelling::new(text),
            width,
            TextRange::empty(0.into()),
            |_| true,
        )
        .map(|result| result.map(|candidate| candidate.message))
    };
    assert_eq!(
        read("0314e-2", Some(Precision::Single))?,
        Some("approximate value of `f32::consts::PI` found")
    );
    assert!(read("3.1400", Some(Precision::Single))?.is_some());
    assert_eq!(read("3.1414", Some(Precision::Single))?, None);
    assert_eq!(
        read("2.7183", Some(Precision::Double))?,
        Some("approximate value of `f64::consts::E` found")
    );
    assert_eq!(read("2.71830", Some(Precision::Double))?, None);
    assert!(read("00.70711", None)?.is_some());
    assert_eq!(read("0.707", None)?, None);
    assert_eq!(read("0.70700", None)?, None);
    assert_eq!(read("1.4140", None)?, None);
    assert!(read("1.6180", None)?.is_some());
    Ok(())
}
