#![allow(dead_code)]
#![warn(clippy::unnecessary_unwrap)]

fn both(left: Result<u8, u8>, right: Result<u8, u8>) {
    if left.is_ok() && right.is_err() {
        left.unwrap();
        right.unwrap_err();
    }
}

fn neither(left: Result<u8, u8>, right: Result<u8, u8>) {
    if left.is_ok() || right.is_ok() {
        // Either condition can be the reason this branch ran.
        let _ = left.unwrap();
    } else {
        left.unwrap_err();
        right.unwrap_err();
    }
}

fn inverted(left: Result<u8, u8>, right: Result<u8, u8>, active: bool) {
    if active && !(left.is_ok() || right.is_err()) {
        left.unwrap_err();
        right.unwrap();
    }
}

fn replace(value: &mut Result<u8, u8>) {
    *value = Err(0);
}

fn changed(mut value: Result<u8, u8>, active: bool) {
    if active && value.is_ok() {
        value = Err(0);
        let _ = value.unwrap();
    }
}

fn borrowed(mut value: Result<u8, u8>, active: bool) {
    if value.is_ok() && active {
        replace(&mut value);
        let _ = value.unwrap();
    }
}

fn shadowed(value: Result<u8, u8>, other: Result<u8, u8>, active: bool) {
    if value.is_ok() && active {
        let value = other;
        let _ = value.unwrap();
    }
}

struct Custom;

impl Custom {
    fn is_ok(&self) -> bool { true }
    fn unwrap(self) {}
}

fn custom(value: Custom, active: bool) {
    if value.is_ok() && active {
        value.unwrap();
    }
}

fn main() {}
