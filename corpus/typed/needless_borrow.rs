#![warn(clippy::needless_borrow)]
#![allow(dead_code)]

fn shared(_: &i32) {}
fn mutable(_: &mut i32) {}
fn double_shared(_: &&i32) {}
fn double_mutable(_: &mut &mut i32) {}
fn generic<T>(_: T) {}
fn generic_ref<T>(_: &T) {}

struct Reader;
impl Reader {
    fn read(&self, _: &i32) {}
}

fn direct() {
    let number = 1;
    let reference = &number;
    shared(&&number);
    shared(&reference);
    shared((&&number));
    Reader.read(&reference);

    let mut number = 2;
    mutable(&mut &mut number);
    let mut reference = &mut number;
    mutable(&mut reference);
}

fn required() {
    let number = 1;
    shared(&number);
    double_shared(&&number);
    generic(&&number);
    generic_ref(&&number);

    let mut number = 2;
    mutable(&mut number);
    double_mutable(&mut &mut number);
    generic(&mut &mut number);
}

#[allow(clippy::needless_borrow)]
fn allowed(number: i32, mut other: i32) {
    shared(&&number);
    mutable(&mut &mut other);
}

fn main() {}
