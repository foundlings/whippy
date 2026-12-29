#![crate_type = "lib"]
#![warn(clippy::manual_clamp)]
#![allow(clippy::min_max)]

use core::cmp::{max as upper, min as lower};

const FLOOR: i32 = -9;
const CEILING: i32 = 17;

pub fn permutations(input: i32) -> [i32; 8] {
    [
        upper(lower(input, CEILING), FLOOR),
        lower(upper(input, FLOOR), CEILING),
        upper(FLOOR, lower(input, CEILING)),
        lower(CEILING, upper(input, FLOOR)),
        upper(lower(CEILING, input), FLOOR),
        lower(upper(FLOOR, input), CEILING),
        upper(FLOOR, lower(CEILING, input)),
        lower(CEILING, upper(FLOOR, input)),
    ]
}

pub fn equal(input: i32) -> i32 {
    upper(lower(input, 5), 5)
}

pub fn reversed(input: i32) -> i32 {
    upper(lower(input, FLOOR), CEILING)
}

pub fn constant() -> i32 {
    upper(lower(12, CEILING), FLOOR)
}

pub mod custom {
    fn min(x: i32, y: i32) -> i32 {
        x - y
    }

    fn max(x: i32, y: i32) -> i32 {
        x + y
    }

    pub fn both(input: i32) -> i32 {
        max(min(input, 17), -9)
    }

    pub fn mixed(input: i32) -> i32 {
        max(core::cmp::min(input, 17), -9)
    }
}

#[clippy::msrv = "1.49"]
pub fn older(input: i32) -> i32 {
    core::cmp::max(core::cmp::min(input, 17), -9)
}
