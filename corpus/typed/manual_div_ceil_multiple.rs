#![crate_type = "lib"]
#![warn(clippy::manual_div_ceil)]

pub fn rounded(value: u32, borrowed: &u32) -> [u32; 3] {
    [
        value.next_multiple_of(4) / 4,
        u32::next_multiple_of(value, 4) / 4,
        borrowed.next_multiple_of(4) / 4,
    ]
}

pub fn mismatched(value: u32) -> [u32; 2] {
    [
        value.next_multiple_of(5) / 4,
        u32::next_multiple_of(value, 4) / 5,
    ]
}

pub struct Custom(u32);

impl Custom {
    pub fn next_multiple_of(&self, factor: u32) -> u32 {
        self.0 * factor
    }
}

pub fn custom(value: &Custom) -> [u32; 2] {
    [
        value.next_multiple_of(4) / 4,
        Custom::next_multiple_of(value, 4) / 4,
    ]
}

#[clippy::msrv = "1.72"]
pub fn old(value: u32) -> u32 {
    value.next_multiple_of(4) / 4
}
