#![warn(clippy::needless_pass_by_value)]
#![allow(dead_code, unused_must_use)]

type Maybe = Option<String>;
type Nested<T> = Option<Option<T>>;
use std::dbg as inspect;

fn shared(x: String) { dbg!(&x); }
fn alias(x: Maybe) { std::dbg!(&x); }
#[deny(clippy::needless_pass_by_value)]
fn nested(x: Nested<String>) { inspect!(&x); }
fn moved(x: String) { dbg!(x); }
fn mixed(x: String) { dbg!(&x); drop(x); }
fn capture(x: String) { let _run = move || { dbg!(&x); }; }

mod local {
    macro_rules! dbg {
        (&$name:ident) => { drop($name) };
    }
    fn consumes(x: String) { dbg!(&x); }
}
fn main() {}
fn trailing(x: String) { dbg!(& /* shared */ x,); }
fn both(x: String) { dbg!(x.len(), x); }
