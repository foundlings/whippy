#![warn(clippy::needless_lifetimes)]
#![deny(clippy::elidable_lifetime_names)]
#![allow(dead_code, unused_variables)]

fn nested_one<'a>(value: &'a i32) -> Result<&'a i32, ()> {
    Ok(value)
}

fn nested_two_first<'a, 'b>(first: &'a i32, _second: &'b i32) -> Result<&'a i32, ()> {
    Ok(first)
}

fn nested_two_second<'a, 'b>(_first: &'a i32, second: &'b i32) -> Result<&'b i32, ()> {
    Ok(second)
}

fn unrelated_where<'a, T>(value: &'a i32, _other: T) -> Result<&'a i32, ()>
where
    T: Copy,
{
    Ok(value)
}

fn independent_pointer<'a>(
    value: &'a i32,
    _call: fn(&i32) -> &i32,
) -> Result<&'a i32, ()> {
    Ok(value)
}

fn independent_bound<'a, F: Fn(&i32) -> &i32>(value: &'a i32, _call: F) -> Result<&'a i32, ()> {
    Ok(value)
}

fn independent_impl_trait<'a>(
    value: &'a i32,
    _call: impl Fn(&i32) -> &i32,
) -> Result<&'a i32, ()> {
    Ok(value)
}

fn higher_ranked_impl_trait<'a>(
    value: &'a i32,
    call: impl for<'b> Fn(&'b i32) -> &'b i32,
) -> Result<&'a i32, ()> {
    Ok(call(value))
}

fn independent_where_bound<'a, F>(value: &'a i32, _call: F) -> Result<&'a i32, ()>
where
    F: Fn(&i32) -> &i32,
{
    Ok(value)
}

fn repeated<'a>(first: &'a i32, second: &'a i32) -> Result<&'a i32, ()> {
    Ok(first)
}

fn coupled<'a, F: Fn(&'a i32) -> &'a i32>(value: &'a i32, _call: F) -> Result<&'a i32, ()> {
    Ok(value)
}

fn body_use<'a>(value: &'a i32) -> Result<&'a i32, ()> {
    let _: &'a i32 = value;
    Ok(value)
}

fn ambiguous<'a, 'b>(first: &'a i32, second: &'b i32) -> Result<(&'a i32, &'b i32), ()> {
    Ok((first, second))
}

#[allow(clippy::needless_lifetimes)]
fn allowed<'a>(value: &'a i32) -> Result<&'a i32, ()> {
    Ok(value)
}

fn opaque_capture<'a>(value: &'a i32) -> impl Copy + 'a {
    value
}

fn main() {}
struct Holder<'a>(&'a u8);
trait Dropper<'b> {}
fn nested<'a>(x: &'a u8, _: Option<&u8>) -> Result<&'a u8, ()> { Ok(x) }
fn hidden<'a>(x: &'a Holder) -> &'a u8 { x.0 }
fn object<'a>(_: &'a dyn Dropper) -> &'a str { "" }
fn tuple<'a>(x: &'a u8, _: (&u8,)) -> &'a u8 { x }

use std::{rc::Rc, sync::Arc};
struct Owned;
impl Owned {
    #[clippy::msrv = "1.80"]
    fn old<'a>(self: &'a Arc<Self>) -> &'a str { "" }
    #[clippy::msrv = "1.81"]
    fn current<'a>(self: &'a Arc<Self>) -> &'a str { "" }
    #[clippy::msrv = "1.82.0"]
    #[deny(clippy::needless_lifetimes)]
    fn mutable<'a>(self: &'a mut Rc<Self>) -> &'a str { "" }
    #[clippy::msrv = "1.81"]
    fn coupled<'a>(self: &'a Arc<Self>, other: &'a str) -> &'a str { other }
    fn owned<'a>(self: Box<Self>, other: &'a str) -> &'a str { other }
}
trait Explicit {
    #[clippy::msrv = "1.81"]
    fn required<'a>(self: &'a Arc<Self>) -> &'a str;
    #[clippy::msrv = "1.81"]
    fn provided<'a>(self: &'a Rc<Self>) -> &'a str { "" }
    #[clippy::msrv = "1.80"]
    fn older<'a>(self: &'a Arc<Self>) -> &'a str;
    fn boxed<'a>(self: Box<Self>, value: &'a str) -> &'a str;
}

fn callback<'a>(_: &'a str) -> impl Fn(fn(&str)) { |_| () }
#[deny(clippy::needless_lifetimes)]
fn mutable_callback<'a>(_: &'a str) -> impl FnMut(&str) { |_| () }
fn consumed<'a>(_: &'a str) -> impl FnOnce() -> usize { || 1 }
fn tied_callback<'a>(_: &'a str) -> impl Fn(fn(&'a str)) { |_| () }
fn captured<'a>(value: &'a str) -> impl FnOnce() -> usize + 'a { move || value.len() }
