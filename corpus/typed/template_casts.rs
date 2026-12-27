#![warn(clippy::cast_possible_truncation)]
#![allow(dead_code, unused_macros)]

macro_rules! narrow {
    () => { 1.25_f64 as f32 };
}
macro_rules! numeric {
    () => { 1.25_f32 as u32 };
}
macro_rules! unused {
    () => { 2.25_f64 as f32 };
}
macro_rules! widen {
    () => { 1.25_f32 as f64 };
}
macro_rules! nested {
    () => { numeric!() };
}
macro_rules! integer_source {
    () => { 0_u64 as u8 };
}
macro_rules! variant {
    ($target:ty) => { 2.25_f64 as $target };
}

fn main() {
    let _ = narrow!();
    let _ = narrow!();
    let _ = widen!();
    let _ = nested!();
    let _ = integer_source!();
    let _ = variant!(f32);
}

#[allow(clippy::cast_possible_truncation)]
fn allowed() {
    macro_rules! local {
        () => { 3.25_f64 as f32 };
    }
    let _ = local!();
    let _ = narrow!();
}

macro_rules! operand {
    ($value:expr) => { $value as u8 };
}
fn substituted() {
    let _ = operand!(2.25_f64);
    let _ = operand!(1_u8);
}

macro_rules! allowed_statement {
    () => {{
        #[allow(clippy::cast_possible_truncation)]
        let _ = 3.25_f64 as f32;
    }};
}
macro_rules! allowed_nested_statement {
    () => {{
        #[allow(clippy::cast_possible_truncation)]
        let _ = narrow!();
    }};
}
fn generated_scopes() {
    allowed_statement!();
    allowed_nested_statement!();
}

macro_rules! limits {
    () => {{
        let _ = u32::MAX as u8;
        let _ = i64::MIN as i16;
        let _ = 12_u8 as u32;
        let _ = (999_u32 & 255) as u8;
    }};
}
macro_rules! never_called {
    () => { 300_u32 as u8 };
}
fn repeated_limits() {
    limits!();
    limits!();
}
#[deny(clippy::cast_possible_truncation)]
fn denied_integer() {
    let _ = integer_source!();
}
#[allow(clippy::cast_possible_truncation)]
fn allowed_limits() {
    limits!();
}
