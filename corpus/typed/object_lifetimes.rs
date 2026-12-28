#![allow(dead_code)]
#![warn(clippy::needless_lifetimes)]
trait Plain {}
trait Borrowed<'b> {}
use Plain as Renamed;
use Borrowed as Hidden;

fn local<'a>(_: &'a dyn Plain) -> &'a str { "" }
fn standard<'a>(_: &'a dyn std::fmt::Debug) -> &'a str { "" }
#[deny(clippy::needless_lifetimes)]
fn alias<'a>(_: &'a dyn Renamed) -> &'a str { "" }

fn hidden<'a>(_: &'a dyn Hidden) -> &'a str { "" }
fn ambiguous<'a>(_: &'a dyn Plain, _: &u8) -> &'a str { "" }
fn coupled<'a>(_: &'a dyn Borrowed<'a>) -> &'a str { "" }
#[allow(clippy::needless_lifetimes)]
fn allowed<'a>(_: &'a dyn Plain) -> &'a str { "" }
fn main() {}
