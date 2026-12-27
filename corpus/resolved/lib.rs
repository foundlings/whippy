#![allow(unused)]
use std::collections::HashMap;
use std::sync::Mutex as Lock;
use std::sync::RwLock;
use std::env::var as read_variable;

mod own {
    pub struct HashMap;
    pub fn sleep() {}
    pub struct Mutex;
    impl Mutex {
        pub fn unwrap_or(self) {}
    }
}

#[must_use]
pub struct Token;

#[derive(Clone, Copy)]
pub struct Point(u8);

#[derive(Clone)]
pub struct Named(String);

pub struct Holder;
impl Holder {
    #[must_use]
    pub fn value(&self) -> u8 {
        1
    }
    pub fn quiet(&self) -> u8 {
        1
    }
}

pub trait Source {
    #[must_use]
    fn read(&self) -> u8;
}
impl Source for Holder {
    fn read(&self) -> u8 {
        2
    }
}

#[must_use]
fn important() -> u8 {
    3
}
fn plain() -> u8 {
    4
}
fn fallible() -> Result<u8, u8> {
    Ok(5)
}
fn endless() -> Result<u8, std::convert::Infallible> {
    Ok(6)
}

pub fn methods(r: Result<u8, u8>, o: Option<u8>) {
    let _a = read_variable("x");
    let _b = std::env::var("y");
    std::thread::sleep(std::time::Duration::ZERO);
    let f = std::process::exit;
    let _c = r.unwrap_or(0);
    let _d = o.unwrap_or(0);
    own::sleep();
    own::Mutex.unwrap_or();
}

pub fn types(a: Lock<u8>, b: own::HashMap, c: own::Mutex) {
    let _e: HashMap<u8, u8> = HashMap::new();
    let _f: Option<RwLock<u8>> = None;
}

pub fn discards(h: Holder, t: Token) {
    let _ = important();
    let _ = plain();
    let _ = fallible();
    let _ = endless();
    let _ = h.value();
    let _ = h.quiet();
    let _ = h.read();
    let _ = Token;
    let _ = t;
    let _ = 1 + 1;
    let _kept = important();
}

pub fn clones<T: Copy, U: Clone>(p: Point, n: Named, x: u8, r: &u8, g: T, h: U) {
    let _g = p.clone();
    let _h = n.clone();
    let _i = x.clone();
    let _j = r.clone();
    let _k = g.clone();
    let _l = h.clone();
    let _m = "text".to_owned().clone();
    let _n = "text".clone();
}

mod inner {
    pub struct Grouped;
    impl Grouped {
        pub fn mint() {}
    }
    pub struct Single;
    impl Single {
        pub fn mint() {}
    }
    pub struct Other;
}
pub use inner::{Grouped, Other};
pub use inner::Single;

pub fn reexports() {
    Grouped::mint();
    Single::mint();
}
