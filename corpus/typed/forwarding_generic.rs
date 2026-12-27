#![warn(clippy::redundant_closure)]
#![allow(dead_code)]
fn owned<F: Fn(u32)>(f: F) {
    let run = Box::new(|| Some(4).map(|x| f(x)));
    run();
    f(5);
}
fn shared<F: Fn(u32)>(f: &F) {
    let run = Box::new(|| Some(4).map(|x| f(x)));
    run();
}
#[deny(clippy::redundant_closure)]
fn repeated<F: FnMut(u32)>(mut f: F) {
    Some(4).map(|x| f(x));
    (0..4).for_each(|x| f(x));
    f(5);
}
fn consuming<F: FnOnce(u32)>(f: F) {
    Some(4).map(|x| f(x));
}
fn indirect<F: Fn(u32)>(f: std::sync::Arc<F>) {
    Some(4).map(|x| f(x));
}
fn adjusted<F: Fn(&str)>(f: F, text: &String) {
    Some(text).map(|x| f(x));
}
fn main() {}
