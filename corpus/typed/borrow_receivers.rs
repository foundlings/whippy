#![allow(dead_code)]

struct Item {
    field: u32,
    callable: fn() -> u32,
}

fn projections(item: Item, tuple: (u16, u16)) {
    let _ = (&tuple).0;
    let _ = (&item).field;
    let _ = (&item.callable)();
}

struct Call<F> {
    field: F,
}

impl<F: Fn() -> u32> Call<F> {
    fn shared(&self) -> u32 {
        (&self.field)()
    }
}

impl<F: FnMut() -> u32> Call<F> {
    fn mutable(&mut self) -> u32 {
        (&mut self.field)()
    }
}

trait Choose {
    fn choose(self);
}

impl Choose for &() {
    fn choose(self) {}
}

impl Choose for &u32 {
    fn choose(self) {}
}

impl Choose for u32 {
    fn choose(self) {}
}

#[deny(clippy::needless_borrow)]
fn dispatch() {
    (&()).choose();
    (&&()).choose();
    (&1_u32).choose();
    (&&1_u32).choose();
}

fn slices<T>(slice: &[T]) {
    let _ = (&slice).len();
    let raw = slice as *const [T];
    let _ = unsafe { (&*raw).len() };
}

struct Wrapped(Item);

impl core::ops::Deref for Wrapped {
    type Target = Item;
    fn deref(&self) -> &Item { &self.0 }
}

fn overloaded(wrapped: Wrapped) {
    let _ = (&wrapped).field;
    let _ = (&wrapped).callable;
}

#[allow(clippy::needless_borrow)]
fn allowed(pair: (u32, u32)) {
    let _ = (&pair).0;
}

union Union {
    integer: u32,
}

fn union_field(value: Union) {
    let _ = unsafe { (&value).integer };
}

macro_rules! generated {
    ($pair:expr) => {{ (&$pair).0 }};
}

fn main() {
    let _ = generated!((1, 2));
}

trait SharedDispatch {
    fn dispatch(&self);
}

impl SharedDispatch for Item {
    fn dispatch(&self) {}
}

impl SharedDispatch for &Item {
    fn dispatch(&self) {}
}

fn competing(item: Item) {
    (&&item).dispatch();
    (&&&item).dispatch();
}
