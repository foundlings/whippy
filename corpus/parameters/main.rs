#![allow(dead_code, non_camel_case_types)]

fn absent(input: u8) -> u8 { 0 }
fn raw(r#type: u8, _ignored: u8, _: u8) {}
fn comments<T>(value: T) { /* value */ }
fn mixed(left: u8, right: u8) -> u8 { right }
fn output(unused: u8) { println!("out"); eprintln!("err"); panic!("finished"); }
fn explicit(value: u8) { println!("{}", value); }
fn captured(value: u8) { println!("{value}"); }
fn used(input: u8) -> u8 { input }
struct marker;
fn pattern(marker: marker) {}

#[allow(unused_variables)]
fn quiet(input: u8) {}
#[allow(unused)]
fn group(input: u8) {}
#[deny(unused_variables)]
fn denied(input: u8) {}
#[forbid(unused_variables)]
fn forbidden(input: u8) {}
#[expect(unused_variables, reason = "a placeholder")]
fn expected(input: u8) {}
#[expect(unused_variables, reason = "already used")]
fn identity(input: u8) -> u8 { input }
#[cfg(any())]
fn inactive(input: u8) {}

fn main() {}
