"""Compare explicit opt-in, default silence and daemon reversals with pinned Clippy."""
from ordered_controls import reversal

LINT = "clippy::assigning_clones"
SOURCE = """#![warn(clippy::assigning_clones)]
fn a(mut dst: String, src: &str) { dst = src.to_owned(); }
fn b(dst: &mut String, src: &str) { *dst = src.to_owned(); }
fn c(mut dst: String, src: &str) { dst = ToOwned::to_owned(src); }
fn d(dst: &mut String, src: &str) { *dst = ToOwned::to_owned(src); }
fn e(dst: &mut Box<String>, src: &str) { **dst = src.to_owned(); }
fn alias(mut dst: String) { let src = dst.as_str(); dst = src.to_owned(); }
fn init(src: &str) { let dst: String; dst = src.to_owned(); }
struct Custom;
impl Custom { fn to_owned(&self) -> String { String::new() } }
fn fake(mut dst: String, src: Custom) { dst = src.to_owned(); }
#[allow(clippy::assigning_clones)]
fn quiet(mut dst: String, src: &str) { dst = src.to_owned(); }
fn main() {}
struct Wrap(String);
impl std::ops::Deref for Wrap { type Target=String; fn deref(&self)->&String {&self.0} }
impl std::ops::DerefMut for Wrap { fn deref_mut(&mut self)->&mut String {&mut self.0} }
fn wrapped(dst: &mut Wrap, src: &str) { **dst = src.to_owned(); }
#[clippy::msrv = "1.62"]
fn old(mut dst: String, src: &str) { dst = src.to_owned(); }
#[clippy::msrv = "1.63"]
fn new(mut dst: String, src: &str) { dst = src.to_owned(); }
"""


if __name__ == "__main__":
    default = SOURCE.replace(f"#![warn({LINT})]", "")
    reversal(LINT, SOURCE, (2, 3, 4, 5, 6, 18, 22), default, applicability="Unspecified")
