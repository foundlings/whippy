"""Compare derive_partial_eq_without_eq with the pinned driver and a warm reversal."""
from ordered_controls import reversal

LINT = "clippy::derive_partial_eq_without_eq"
SOURCE = """#![warn(clippy::derive_partial_eq_without_eq)]
#[derive(Debug,PartialEq,Clone)]
pub struct Pair {a:u16,b:String}
#[derive(PartialEq)]
pub struct Wrapper<T>(T);
#[derive(PartialEq)]
pub enum Choice<T> { A(T), B{flag:bool} }
#[derive(PartialEq)]
pub struct Float(f32);
#[derive(PartialEq)]
struct Private(u16);
#[derive(PartialEq)]
#[non_exhaustive]
pub struct Open(u16);
#[derive(PartialEq)]
pub struct Manual(u16);
impl Eq for Manual {}
#[derive(PartialEq,Eq)]
pub struct Already(u8);
#[allow(clippy::derive_partial_eq_without_eq)]
#[derive(PartialEq)]
pub struct Allowed(u8);
#[expect(clippy::derive_partial_eq_without_eq)]
#[derive(PartialEq)]
pub struct Expected(u8);
pub struct OnlyPartial;
impl PartialEq for OnlyPartial {
    fn eq(&self, _: &Self)->bool {true}
}
#[derive(PartialEq)]
pub struct Unknown(OnlyPartial);
#[derive(PartialEq)]
pub struct Evolving { #[non_exhaustive] pub field: u32 }
#[derive(PartialEq)]
pub enum Future { #[non_exhaustive] Next }
fn main(){}
"""


if __name__ == "__main__":
    changed = SOURCE.replace("PartialEq", "PartialEq, Eq", 3)
    reversal(LINT, SOURCE, (2, 4, 6), changed, applicability="MachineApplicable")
