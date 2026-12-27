#![allow(dead_code)]

use std::ops::ControlFlow;

fn result(input: Result<u16, u8>) {
    let _: Result<u16, u8> = input.map(Into::into);
    let _: Result<u16, u8> = input.map_err(Into::into);
    let _: Result<u16, u8> = input.map(From::from);
    let _: Result<u16, u8> = input.map_err(From::from);
    let _: Result<u32, u8> = input.map(From::from);
    let _: Result<u16, u32> = input.map_err(Into::into);
}

#[deny(clippy::useless_conversion)]
fn flow(input: ControlFlow<u16, u8>) {
    let _: ControlFlow<u16, u8> = input.map_break(Into::into);
    let _: ControlFlow<u16, u8> = input.map_continue(From::from);
    let _: ControlFlow<u32, u8> = input.map_break(Into::into);
    let _: ControlFlow<u16, u32> = input.map_continue(From::from);
}

fn iter<T>(input: impl Iterator<Item = T>) {
    let _: Vec<u16> = [1_u16].into_iter().map(From::from).collect();
    let _: Vec<T> = input.map(Into::into).collect();
    let _: Vec<u32> = [1_u16].into_iter().map(Into::into).collect();
}

struct Local;

impl Local {
    fn map(self, callback: impl FnOnce(u16) -> u16) {
        callback(0);
    }

    fn from(value: u16) -> u16 {
        value
    }
}

trait Custom {
    fn into(value: u16) -> u16;
}

impl Custom for Local {
    fn into(value: u16) -> u16 {
        value
    }
}

struct Narrow(u16);

impl From<u16> for Narrow {
    fn from(value: u16) -> Self {
        Self(value)
    }
}

fn unrelated(input: Result<u16, ()>) {
    let _ = input.map(Local::from);
    let _ = input.map(<Local as Custom>::into);
    let _: Result<Narrow, ()> = input.map(Into::into);
    Local.map(Into::into);
}

#[allow(clippy::useless_conversion)]
fn allowed(input: Result<u16, ()>) {
    let _: Result<u16, ()> = input.map(Into::into);
}

macro_rules! generated {
    ($input:expr) => {{ $input.map(Into::into) }};
}

fn main() {
    let _: Result<u16, ()> = generated!(Ok(0_u16));
}

#[allow(clippy::double_parens)]
fn grouped(input: Result<&u16, ()>) {
    let _: Result<&u16, ()> = input.map((<&u16 as Into<&u16>>::into));
}

fn optional(x: Option<u16>) {
    let _: Option<u16> = x.map(Into::into);
    let _: Option<u16> = x.map(From::from);
    let _: Option<u32> = x.map(Into::into);
    let _: Option<Narrow> = x.map(From::from);
    let _: Option<u16> = Option::map(x, Into::into);
    #[allow(clippy::useless_conversion)]
    let _: Option<u16> = x.map(Into::into);
}
