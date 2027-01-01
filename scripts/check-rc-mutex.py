"""Compare standard lock wrappers and exported API exclusions."""
from ordered_controls import reversal

LINT = "clippy::rc_mutex"
SOURCE = """#![warn(clippy::rc_mutex)]
use std::{rc::Rc, sync::{Arc, Mutex}, cell::RefCell};
pub struct State {
    private: Rc<Mutex<u32>>,
    pub visible: Rc<Mutex<u32>>,
}
fn private<T>(_: Rc<Mutex<T>>) {}
pub fn visible(_: Rc<Mutex<u32>>) {}
fn alternatives(_: Arc<Mutex<u32>>, _: Rc<RefCell<u32>>) {}
mod custom {
    struct Rc<T>(T);
    struct Mutex<T>(T);
    fn wrappers(_: Rc<std::sync::Mutex<i32>>, _: std::rc::Rc<Mutex<i32>>) {}
}
#[allow(clippy::rc_mutex)]
fn quiet(_: Rc<Mutex<u32>>) {}
fn main() {}
"""

if __name__ == "__main__":
    changed = SOURCE.replace("fn private", "pub fn private")
    reversal(LINT, SOURCE, (4, 7), changed, (4,))
