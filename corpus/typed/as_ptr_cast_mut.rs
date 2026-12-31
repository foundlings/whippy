#![allow(dead_code)]
#![warn(clippy::as_ptr_cast_mut)]

struct MutableReceiver(Vec<u8>);
impl MutableReceiver {
    fn as_ptr(&mut self) -> *const u8 {
        self.0.as_mut_ptr() as *const u8
    }
}

struct ValueReceiver(*const u8);
impl ValueReceiver {
    fn as_ptr(self) -> *const u8 {
        self.0
    }
}

fn main() {
    let mut string = String::new();
    let _ = string.as_ptr() as *mut u8;
    let _ = string.as_ptr() as *mut _;

    let mut vector = Vec::<u8>::new();
    let _ = vector.as_ptr() as *mut u8;

    let slice: &[u8] = &[];
    let _ = slice.as_ptr() as *mut u8;

    let _ = string.as_ptr() as *const u8;
    let _ = string.as_mut_ptr() as *mut u8;
    let _ = string.as_mut_ptr() as *const u8;
    let _ = std::ptr::NonNull::dangling().as_ptr() as *mut u8;
    let _ = MutableReceiver(Vec::new()).as_ptr() as *mut u8;
    let _ = ValueReceiver(std::ptr::NonNull::dangling().as_ptr()).as_ptr() as *mut u8;
    let _ = (std::hint::black_box(string.as_ptr())) as *mut u8;
}

#[allow(clippy::as_ptr_cast_mut)]
fn suppressed() {
    let string = String::new();
    let _ = string.as_ptr() as *mut u8;
}

#[expect(clippy::as_ptr_cast_mut)]
fn expected() {
    let string = String::new();
    let _ = string.as_ptr() as *mut u8;
}

#[deny(clippy::as_ptr_cast_mut)]
fn denied() {
    let string = String::new();
    let _ = string.as_ptr() as *mut u8;
}
