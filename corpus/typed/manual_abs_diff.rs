#![allow(dead_code, unused)]
#![warn(clippy::manual_abs_diff)]

use std::time::Duration;

fn arbitrary() -> usize {
    6
}

fn main() {
    let low = 4usize;
    let high = 9usize;
    let other_low = 2usize;
    let other_high = 13usize;

    let _ = if 5 > high { 5 - high } else { high - 5 }; // lint
    let _ = if low > 5 { low - 5 } else { 5 - low }; // lint
    let _ = if (low + high) > (other_low + other_high) { // lint
        (low + high) - (other_low + other_high)
    } else {
        (other_low + other_high) - (low + high)
    };
    let _ = if (low + high) < (other_low + other_high) { // lint
        (other_low + other_high) - (low + high)
    } else {
        (low + high) - (other_low + other_high)
    };

    let first = Duration::from_secs(4);
    let second = Duration::from_secs(9);
    let _ = if first > second { first - second } else { second - first }; // lint

    let _ = if low > high { low - high } else { high - low }; // quiet reversed
    let _ = if (low + high) > (other_low + other_high) {
        (low + high) - (other_low + other_low)
    } else {
        (other_low + other_high) - (low + high)
    }; // quiet mismatched sum
    let _ = if low > high { high - low } else { high - low }; // quiet same subtraction
    let _ = if low > high {
        (low - high) as u32
    } else {
        (high - low) as u32
    }; // quiet cast
    let signed_low = -3i32;
    let signed_high = 4i32;
    let _ = if signed_low > signed_high {
        signed_low - signed_high
    } else {
        signed_high - signed_low
    }; // quiet signed plain subtraction
    let _ = if arbitrary() > high {
        arbitrary() - high
    } else {
        high - arbitrary()
    }; // quiet call

    #[derive(PartialEq, PartialOrd)]
    struct Number(u32);
    impl std::ops::Sub for Number {
        type Output = Self;
        fn sub(self, rhs: Self) -> Self::Output {
            Self(self.0 - rhs.0)
        }
    }
    let left = Number(3);
    let right = Number(7);
    let _ = if left < right { right - left } else { left - right }; // quiet overloaded
}

fn reference_difference(left: &usize, right: &usize) -> usize {
    if left < right { // lint
        right - left
    } else {
        left - right
    }
}

#[allow(clippy::manual_abs_diff)]
fn suppressed(left: usize, right: usize) -> usize {
    if left > right { left - right } else { right - left } // quiet suppressed
}
