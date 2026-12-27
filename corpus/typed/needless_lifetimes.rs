#![warn(clippy::needless_lifetimes)]
#![allow(dead_code, mismatched_lifetime_syntaxes)]

fn distinct<'a, 'b>(_: &'a u16, _: &'b mut i32) {}
fn pair<'a>(source: &'a [u8], _: bool) -> &'a [u8] { source }
fn implicit_output<'a>(source: &'a str) -> &str { source }
fn mixed<'a, 'b>(_: &'a i32, value: &'b bool) -> &'b bool { value }
fn unrelated_tie<'a, 'b>(value: &'a u8, _: &'a u8, _: &'b u8) -> &'a u8 { value }
fn static_input<'a>(_: &'static u8, _: &'a u8) {}

fn tied<'a>(_: &'a u8, _: &'a u8) {}
fn ambiguous<'a>(value: &'a u8, _: &u8) -> &'a u8 { value }
fn static_only(_: &'static u8) -> &'static u8 { &0 }
fn body<'a>(value: &'a u8) { let _: &'a u8 = value; }
fn bounded<'a, T>(_: &'a T) where T: 'a {}

#[allow(clippy::needless_lifetimes)]
fn allowed<'a>(_: &'a u8) {}

struct Counter(u8);
impl Counter {
    fn get<'a>(&'a self) -> &'a u8 { &self.0 }
    fn independent<'a, 'b>(&'a self, _: &'b i32) -> &'a u8 { &self.0 }
    fn from_input<'a, 'b>(&'a self, value: &'b u8) -> &'b u8 { value }
    fn receiver_tied<'a>(&'a self, _: &'a u8) {}
}

fn main() {}
