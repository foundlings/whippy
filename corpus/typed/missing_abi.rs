#![allow(dead_code)]
#![warn(missing_abi)]

extern fn omitted_function() {} // expect
extern "C" fn explicit_c_function() {}
extern "system" fn explicit_system_function() {}

type OmittedPointer = extern fn(); // expect
type ExplicitCPointer = extern "C" fn();
type ExplicitSystemPointer = extern "system" fn();

unsafe extern { // expect
    fn omitted_block_function();
}

unsafe extern "C" {
    fn explicit_block_function();
}

fn ordinary() {}
extern crate std;
const SOURCE_LIKE_TEXT: &str = "extern fn pretend()";

#[allow(missing_abi)]
extern fn locally_allowed() {}

#[expect(missing_abi)]
type ExpectedPointer = extern fn();

fn main() {}
