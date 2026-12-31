#![warn(clippy::manual_div_ceil)]

pub fn shared(value: u64, divisor: &u64) -> u64 {
    (value + divisor - 1) / divisor // lint
}

pub fn different(value: u64, divisor: &u64, other: &u64) -> u64 {
    (value + other - 1) / divisor // quiet: the adjustment uses a different binding
}

pub fn not_ceiling(value: u64, divisor: &u64) -> u64 {
    (value + divisor - 2) / divisor // quiet: adjustment is not one less
}

pub fn signed(value: i32, divisor: &i32) -> i32 {
    (value + divisor - 1) / divisor // quiet: signed division lacks int_roundings
}

fn main() {
    let _ = shared(33, &8);
}
