#![allow(dead_code)]
#![warn(clippy::unnecessary_cast)]

type BytePointer = *const u8;
type Byte = u8;

fn parameter<T>(pointer: *const T) -> *const T {
    pointer as *const T
}

fn nested(pointer: *mut *const u8) -> *mut *const u8 {
    pointer as *mut *const u8
}

fn generic<T>(pointer: *const T) -> *const T {
    pointer
}

fn main() {
    let mut bytes = [1_u8, 2];
    let pointer = bytes.as_ptr();
    let _ = bytes.as_ptr() as *const u8;
    let _ = bytes.as_mut_ptr() as *mut u8;
    let _ = generic::<u8>(pointer) as *const u8;
    let _ = std::ptr::null() as *const u8;
    let _ = pointer as *const u8 as *mut u8;
    let _ = pointer as *const u16;
    let _ = pointer as *mut u8;
    let _: BytePointer = pointer as BytePointer;
    let _ = pointer as *const Byte;
    let _: *const u8 = pointer as *const _;
    let _: *const u8 = pointer as _;
    let _ = std::ptr::null::<std::ffi::c_char>() as *const std::ffi::c_char;
}

#[cfg(all())]
struct Configured;

#[cfg_attr(all(), repr(C))]
struct ConfiguredRepresentation;

fn configured(
    first: *const Configured,
    second: *const ConfiguredRepresentation,
) {
    let _ = first as *const Configured;
    let _ = second as *const ConfiguredRepresentation;
}
