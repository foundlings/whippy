#![warn(clippy::wildcard_enum_match_arm)]
#![deny(clippy::match_wildcard_for_single_variants)]
#![allow(dead_code, clippy::single_match, clippy::match_same_arms)]
#[derive(Copy, Clone)]
enum Color { Red, Green, Blue, Pixel(u8, u8) }
#[derive(Copy, Clone)]
enum Option { Some(u8), None }
#[derive(Copy, Clone)]
enum Result { Ok(i32), Err(i32) }
#[non_exhaustive]
enum Open { A, B, C }
use Color as Paint;
use std::option::Option as Standard;
use std::result::Result as Fallible;
fn select(x: Color, local: Option, custom: Result, real: Standard<u8>, value: Fallible<u8, u8>, open: Open) {
    match x { Color::Red => (), _ => () }
    match x { Color::Red | Paint::Green | Paint::Blue => (), other => drop(other) }
    match x { Paint::Red | Color::Green => (), Paint::Pixel(a, _) => drop(a), _ => () }
    match x { Paint::Red | Color::Green => (), Paint::Pixel(2, _) => (), _ => () }
    match x { Color::Red | Color::Green => (), Color::Blue if false => (), _ => () }
    match x { Color::Red | Color::Green | Color::Blue => (), Color::Pixel(..) => () }
    match &x { &Color::Red => (), &Paint::Blue => (), &Color::Green => (), &_ => () }
    match local { Option::Some(_) => (), _ => () }
    match local { Option::Some(23) => (), _ => () }
    match custom { Result::Ok(_) => (), _ => () }
    match real { Some(1) => (), _ => () }
    match real { Some(_) => (), _ => () }
    match value { Err(_) => (), other => drop(other) }
    match open { Open::A => (), Open::B => (), _ => () }
    #[allow(clippy::wildcard_enum_match_arm, clippy::match_wildcard_for_single_variants)]
    match local { Option::Some(_) => (), _ => () }
    match x { Color::Red => (), Color::Green => (), _ if false => (), Color::Blue => (), _ => () }
}
fn main() {}
