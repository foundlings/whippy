#![allow(unused)]
use helper::{ext_body, ext_pass};
use helper::chain_middle as renamed;
use std::println as out;
macro_rules! loc_body {
    ($x:expr) => {{
        let _ = $x.unwrap();
        eprint!("e");
        if false {
            panic!("boom");
        }
    }};
}
macro_rules! loc_pass {
    ($($t:tt)*) => {{ $($t)* }};
}
mod shadow {
    macro_rules! println {
        ($($t:tt)*) => {};
    }
    pub fn quiet() {
        println!("own");
    }
}
fn direct(x: Option<u8>) {
    println!("d");
    print!("d");
    eprintln!("d");
    std::eprint!("d");
    dbg!(1);
    out!("aliased");
    if false {
        panic!("d");
    }
}
fn inside_macros(x: Option<u8>, r: Result<u8, String>) {
    let _ = vec![x.unwrap()];
    let _ = format!("{}", x.expect("present"));
    assert_eq!(r.unwrap(), 1);
    loc_pass!(x.unwrap(); println!("a"););
    ext_pass!(x.unwrap(); println!("b"););
}
fn hidden(x: Option<u8>) {
    loc_body!(x);
    ext_body!(x);
}
macro_rules! chain_start {
    () => {
        renamed!()
    };
}
macro_rules! calm_start {
    () => {
        helper::calm_middle!()
    };
}
fn chains() {
    chain_start!();
    calm_start!();
}
#[allow(clippy::disallowed_macros)]
fn silenced() {
    chain_start!();
}
const C: () = {
    if false {
        panic!("const");
    }
};
fn main() {}
