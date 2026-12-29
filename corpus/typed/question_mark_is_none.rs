#![crate_type = "lib"]
#![feature(try_blocks)]
#![warn(clippy::question_mark)]

pub fn with_semicolon(value: Option<u8>) -> Option<u8> {
    if value.is_none() {
        return None;
    }
    value
}

pub fn without_semicolon(value: Option<u8>) -> Option<u8> {
    if value.is_none() {
        return None
    }
    value
}

pub struct Custom;

impl Custom {
    pub fn is_none(&self) -> bool {
        false
    }
}

pub fn custom(value: Custom) -> Option<u8> {
    if value.is_none() {
        return None
    }
    Some(1)
}

pub const fn constant(value: Option<u8>) -> Option<u8> {
    if value.is_none() {
        return None
    }
    value
}

pub fn try_body(value: Option<u8>) -> Option<u8> {
    let inner: Option<u8> = try {
        if value.is_none() {
            return None
        }
        1
    };
    inner.or(Some(2))
}

pub fn conditional(value: Option<u8>) -> Option<u8> {
    if value.is_none() {
        #[cfg(any())]
        return None;
    }
    value
}
