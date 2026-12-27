#![allow(clippy::wildcard_in_or_patterns, clippy::match_same_arms, clippy::single_match, unreachable_patterns)]
use shapes::Open;

#[derive(Clone, Copy)]
pub enum Color { Red, Green, Blue }

pub fn inspect(value: Color, number: u8, external: Open) {
    match value { Color::Red => (), _ => () }
    match value { Color::Green => (), other => drop(other) }
    match value { Color::Blue => (), Color::Green | _ => () }
    match value { Color::Blue => (), Color::Green | Color::Red => () }
    match value { Color::Blue => (), other if number == 1 => drop(other), Color::Red | Color::Green => () }
    match number { 1 => (), _ => () }
    match external { Open::First => (), _ => () }
    match external { Open::First => (), Open::Last => (), _ => () }
}
