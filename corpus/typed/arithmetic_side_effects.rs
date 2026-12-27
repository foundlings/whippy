#![allow(clippy::op_ref, clippy::identity_op, clippy::assign_op_pattern)]
use std::num::{Saturating, Wrapping};
use std::ops::{Add, AddAssign, Neg, Shl, ShrAssign, BitAnd};

#[derive(Clone, Copy)]
pub struct Meter;
impl Add for Meter { type Output = Self; fn add(self, _: Self) -> Self { self } }
impl AddAssign<&Self> for Meter { fn add_assign(&mut self, _: &Self) {} }
impl Neg for Meter { type Output = Self; fn neg(self) -> Self { self } }
impl Shl<u8> for Meter { type Output = Self; fn shl(self, _: u8) -> Self { self } }
impl ShrAssign for Meter { fn shr_assign(&mut self, _: Self) {} }
impl BitAnd for Meter { type Output = Self; fn bitand(self, _: Self) -> Self { self } }

pub fn operators(mut a: Meter, b: Meter, mut n: i32, m: &i32) {
    let _ = a + b;
    a += &b;
    let _ = -a;
    let _ = a << 1u8;
    a >>= b;
    let _ = a & b;
    let _ = -m;
    n += &2;
    let _ = &3 + n;
    let _ = &3 + 4;
    let _ = &n / &2;
    let _ = n * &1;
    let _ = n + &0;
    let _ = n >> 1;
    let _ = Wrapping(n) + Wrapping(n);
    let _ = Saturating(n) * Saturating(n);
    let _ = 1.0f64 + &2.0;
    let _ = String::new() + "ok";
}
