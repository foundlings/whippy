#![allow(dead_code, unused, function_casts_as_integer)]
#![warn(
    clippy::fn_to_numeric_cast_any,
    clippy::fn_to_numeric_cast,
    clippy::fn_to_numeric_cast_with_truncation
)]

fn foo() -> u8 {
    0
}

fn generic_foo<T>(value: T) -> T {
    value
}

trait Trait {
    fn static_method() -> u32 {
        2
    }
}

struct Struct;
impl Trait for Struct {}

fn function_items() {
    let _ = foo as i8; // any trunc
    let _ = foo as i16; // any trunc
    let _ = foo as i32; // any trunc
    let _ = foo as i64; // any wide
    let _ = foo as i128; // any wide
    let _ = foo as isize; // any wide
    let _ = foo as u8; // any trunc
    let _ = foo as u16; // any trunc
    let _ = foo as u32; // any trunc
    let _ = foo as u64; // any wide
    let _ = foo as u128; // any wide
    let _ = foo as usize; // any
}

fn associated_and_pointer(callback: fn()) {
    let _ = Struct::static_method as usize; // any
    let _ = callback as usize; // any
}

fn generic_trait_method<T: Trait>() {
    let _ = T::static_method as usize; // any
}

fn closure_to_function_pointer() {
    let closure = |value| value * 2_u32;
    let _ = (closure as fn(u32) -> u32) as usize; // any
}

fn quiet_shapes() {
    let _ = foo as *const (); // quiet
    let _ = foo as *mut (); // quiet
    let _ = foo as fn() -> u8; // quiet
    let _ = generic_foo as fn(usize) -> usize; // quiet
    let closure = |value| value;
    let _ = closure as fn(usize) -> usize; // quiet
}

#[allow(
    clippy::fn_to_numeric_cast_any,
    clippy::fn_to_numeric_cast,
    clippy::fn_to_numeric_cast_with_truncation
)]
fn quiet_allow(callback: fn()) {
    let _ = callback as usize; // quiet
}

#[expect(
    clippy::fn_to_numeric_cast_any,
    clippy::fn_to_numeric_cast,
    clippy::fn_to_numeric_cast_with_truncation
)]
fn quiet_expect(callback: fn()) {
    let _ = callback as usize; // quiet
}

fn main() {}
