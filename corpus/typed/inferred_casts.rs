#![allow(dead_code)]

fn casts(value: *const u8) {
    let _ = value as _;
    let _ = value as *const _;
    let _ = value as *mut _;
    let _ = value as u8;
    let _ = value as *const u8;
    let _ = value as Option<_>;
    let _ = value as *const [_; 1];
}

macro_rules! generated { ($value:expr) => { $value as _ } }
fn generated_cast(value: u8) { let _ = generated!(value); }
