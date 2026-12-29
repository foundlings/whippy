#![crate_type = "lib"]
#![warn(clippy::modulo_arithmetic)]

pub fn signed(a: i32, mut b: i32) -> [i32; 3] {
    b %= a;
    [a % b, -4 % 3, (1 - 4) % (1 + 2)]
}

pub fn constants() -> [i32; 2] {
    [5 % 3, -5 % -3]
}

pub fn unsigned(a: u32, b: u32) -> u32 {
    a % b
}

pub struct Custom(i32);

impl std::ops::Rem for Custom {
    type Output = Self;
    fn rem(self, divisor: Self) -> Self {
        Self(self.0.rem_euclid(divisor.0))
    }
}

pub fn overloaded(a: Custom, b: Custom) -> Custom {
    a % b
}

const ZERO: i32 = 0;

pub fn compare(a: i32, b: i32) -> [bool; 4] {
    [a % b == 0, a % b != ZERO, 0 == a % b, ZERO != a % b]
}
