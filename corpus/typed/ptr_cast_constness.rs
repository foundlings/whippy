#![allow(dead_code)]
#![warn(clippy::ptr_cast_constness)]

unsafe fn generic<T, U>(pointer: *const T, mutable: *mut U) {
    let _ = pointer as *mut T;
    let _ = mutable as *const U;
}

unsafe fn nested(pointer: *const *const u32) {
    let _ = *pointer as *mut u32;
}

fn directions(pointer: *const u32, mutable: *mut u32) {
    let _ = pointer as *mut u32;
    let _ = mutable as *const u32;
}

#[clippy::msrv = "1.64"]
fn below(pointer: *const u32, mutable: *mut u32) {
    let _ = pointer as *mut u32;
    let _ = mutable as *const u32;
}

#[clippy::msrv = "1.65"]
fn boundary(pointer: *const u32, mutable: *mut u32) {
    let _ = pointer as *mut u32;
    let _ = mutable as *const u32;
}

fn excluded(pointer: *const u32, mutable: *mut u32, other: *const i32) {
    let _ = pointer as *const u32;
    let _ = pointer as *mut i32;
    let _ = pointer as _;
    let _ = pointer as *mut _;
    let _ = mutable.cast_const();
    let _ = std::ptr::null::<u32>() as *mut u32;
    let _ = other;
}

fn lifetime_change<'a>(pointer: *mut &'a ()) -> *const &'static () {
    pointer as *const &'static ()
}

#[allow(clippy::ptr_cast_constness)]
fn suppressed(pointer: *const u32) { let _ = pointer as *mut u32; }

#[expect(clippy::ptr_cast_constness)]
fn expected(pointer: *const u32) { let _ = pointer as *mut u32; }
