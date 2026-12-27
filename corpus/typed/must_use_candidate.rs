#![allow(unused)]
use std::sync::atomic::{AtomicBool, Ordering};
use std::sync::Arc;

#[must_use]
pub struct Token;

pub struct Plain(u8);

pub fn pure(value: u8) -> u8 {
    value
}
impl Plain {
    pub fn get(&self) -> u8 {
        self.0
    }
    pub fn set(&mut self, value: u8) -> u8 {
        self.0 = value;
        value
    }
    fn private(&self) -> u8 {
        self.0
    }
    pub(crate) fn crate_only(&self) -> u8 {
        self.0
    }
}
pub trait Named {
    fn name(&self) -> u8 {
        1
    }
}
impl Named for Plain {
    fn name(&self) -> u8 {
        2
    }
}
mod hidden {
    pub fn unreachable_from_outside() -> u8 {
        1
    }
    pub fn exported_again() -> u8 {
        2
    }
    pub struct Secret;
    impl Secret {
        pub fn value(&self) -> u8 {
            3
        }
    }
}
pub use hidden::exported_again;
pub mod open {
    pub fn visible() -> u8 {
        4
    }
}
pub fn unit() {}
pub fn already() -> Token {
    Token
}
pub fn boxed() -> Box<Token> {
    Box::new(Token)
}
pub fn fallible() -> Result<u8, u8> {
    Ok(1)
}
pub fn optional() -> Option<u8> {
    None
}
pub fn mutates(value: &mut u8) -> u8 {
    *value
}
pub fn shared_state(flag: &AtomicBool) -> bool {
    flag.load(Ordering::SeqCst)
}
pub fn counted(value: Arc<u8>) -> u8 {
    *value
}
pub const fn constant() -> u8 {
    5
}
static mut COUNTER: u8 = 0;
pub fn touches_static() -> u8 {
    unsafe {
        COUNTER += 1;
        COUNTER
    }
}
pub async fn future() -> u8 {
    6
}
pub fn iterator() -> impl Iterator<Item = u8> {
    std::iter::empty()
}
fn double(value: u8) -> u8 {
    value
}
pub fn passes_function(value: Option<u8>) -> u8 {
    value.map(double).unwrap_or(0)
}
pub fn passes_constructor(value: u8) -> Option<u8> {
    Some(value).and_then(Some)
}
pub fn passes_closure(value: Option<u8>) -> u8 {
    value.map(|inner| inner).unwrap_or(0)
}
const LIMIT: u8 = 3;
pub fn passes_constant(value: Option<u8>) -> u8 {
    value.unwrap_or(LIMIT)
}
pub trait Clock {}
pub fn takes_object(clock: Arc<dyn Clock>) -> u8 {
    1
}
pub fn takes_generic<T>(value: &T) -> u8 {
    1
}
pub fn takes_callback(callback: fn() -> u8) -> u8 {
    1
}
pub fn takes_flag(flag: AtomicBool) -> u8 {
    1
}
pub fn takes_list(flags: Vec<AtomicBool>) -> u8 {
    1
}
pub fn takes_text(text: &str, list: &[u8]) -> u8 {
    1
}
