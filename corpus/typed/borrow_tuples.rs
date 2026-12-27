#![warn(clippy::needless_borrow)]
#![allow(dead_code, unused_variables)]

struct Custom;
impl Custom {
    fn unwrap_or<T>(self, _: T) {}
}
fn generic<T>(_: T) {}

fn shared(x: &i32, y: &str) {
    let one: (&str,) = (&"text",);
    let pair: (&i32, &str) = (&x, &y);
    let mixed: (&&i32, &str) = (&x, &y);
    let needed: (&&i32, &&str) = (&x, &y);
    let inferred = (&x, &y);
    generic((&x, &y));
    Custom.unwrap_or((&x, &y));
}

#[deny(clippy::needless_borrow)]
fn defaults(x: &i32, y: &str) {
    let option = Some((x,));
    let tuple = (x,);
    let _ = option.unwrap_or((&tuple.0,));
    let _ = Some((x, y)).unwrap_or((&x, &y));
    let _ = Some((&x, y)).unwrap_or((&x, &y));
}
fn main() {}

struct Local;
impl Local {
    fn unwrap_or(self, _: (&i32,)) {}
}
fn custom(x: &i32) {
    Local.unwrap_or((&x,));
}
