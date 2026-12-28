#![no_std]
#![crate_type = "lib"]
#![allow(dead_code)]
#[panic_handler]
fn fault(_: &core::panic::PanicInfo<'_>) -> ! {
    loop {}
}
fn idle() -> ! {
    loop {}
}
