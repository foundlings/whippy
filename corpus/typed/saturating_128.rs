#![warn(clippy::manual_saturating_arithmetic)]
#![allow(dead_code)]

fn written_128_extrema(
    signed: i128,
    unsigned: u128,
    small: u32,
) {
    let _positive_u128 = unsigned.checked_add(1).unwrap_or(
        340_282_366_920_938_463_463_374_607_431_768_211_455,
    ); // control: positive-u128-max
    let _positive_i128 = signed.checked_add(1).unwrap_or(
        170_141_183_460_469_231_731_687_303_715_884_105_727,
    ); // control: positive-i128-max
    let _negative_i128 = signed.checked_add(-1).unwrap_or(
        -170_141_183_460_469_231_731_687_303_715_884_105_728,
    ); // control: negative-i128-min
    let _subtract_positive = signed.checked_sub(1).unwrap_or(
        -170_141_183_460_469_231_731_687_303_715_884_105_728,
    ); // control: subtract-positive-i128-min
    let _subtract_negative = signed.checked_sub(-1).unwrap_or(
        170_141_183_460_469_231_731_687_303_715_884_105_727,
    ); // control: subtract-negative-i128-max
    let _unsigned_default = small.checked_sub(1).unwrap_or_default(); // control: unsigned-sub-default

    let _near_u128_max = unsigned.checked_add(1).unwrap_or(
        340_282_366_920_938_463_463_374_607_431_768_211_454,
    );
    let _near_i128_max = signed.checked_add(1).unwrap_or(
        170_141_183_460_469_231_731_687_303_715_884_105_726,
    );
    let _near_i128_min = signed.checked_sub(1).unwrap_or(
        -170_141_183_460_469_231_731_687_303_715_884_105_727,
    );
    let _wrong_sign_add = signed.checked_add(1).unwrap_or(
        -170_141_183_460_469_231_731_687_303_715_884_105_728,
    );
    let _wrong_sign_sub = signed.checked_sub(-1).unwrap_or(
        -170_141_183_460_469_231_731_687_303_715_884_105_728,
    );
    let _signed_default = signed.checked_sub(1).unwrap_or_default();
    let _unsigned_add_default = unsigned.checked_add(1).unwrap_or_default();
    let _unsigned_mul_default = unsigned.checked_mul(2).unwrap_or_default();
}

struct Wrapped(u32);

trait LocalCheckedArithmetic {
    fn checked_sub(self, amount: i32) -> Option<Self>
    where
        Self: Sized;
}

impl LocalCheckedArithmetic for Wrapped {
    fn checked_sub(self, _amount: i32) -> Option<Self> {
        Some(self)
    }
}

fn custom_method(value: Wrapped) {
    let _ = value.checked_sub(1).unwrap_or(Wrapped(0));
}

#[allow(clippy::manual_saturating_arithmetic)]
fn suppressed(value: i128) {
    let _ = value.checked_add(1).unwrap_or(i128::MAX);
}

fn main() {}
