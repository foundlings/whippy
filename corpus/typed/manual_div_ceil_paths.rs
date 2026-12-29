#![crate_type = "lib"]
#![warn(clippy::manual_div_ceil)]

pub fn unsigned(value: u32, divisor: u32) -> [u32; 3] {
    [
        (value + (divisor - 1)) / divisor,
        ((divisor - 1) + value) / divisor,
        (value + divisor - 1) / divisor,
    ]
}

pub fn different(value: u32, divisor: u32, offset: u32) -> [u32; 2] {
    [
        (value + (offset - 1)) / divisor,
        (value + divisor - 2) / divisor,
    ]
}

pub fn signed(value: i32, divisor: i32) -> i32 {
    (value + divisor - 1) / divisor
}

#[derive(Clone, Copy)]
pub struct Custom(u32);

impl std::ops::Add for Custom {
    type Output = Self;
    fn add(self, other: Self) -> Self {
        Self(self.0 + other.0)
    }
}

impl std::ops::Sub<u32> for Custom {
    type Output = Self;
    fn sub(self, other: u32) -> Self {
        Self(self.0 - other)
    }
}

impl std::ops::Div for Custom {
    type Output = Self;
    fn div(self, other: Self) -> Self {
        Self(self.0 / other.0)
    }
}

pub fn overloaded(value: Custom, divisor: Custom) -> Custom {
    (value + divisor - 1) / divisor
}

#[clippy::msrv = "1.72"]
pub fn old(value: u32, divisor: u32) -> u32 {
    (value + divisor - 1) / divisor
}
