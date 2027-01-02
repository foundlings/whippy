"""Compare one-step integer updates and nearby exclusions."""
from ordered_controls import reversal

LINT = "clippy::missing_const_for_fn"
SOURCE = """#![deny(clippy::missing_const_for_fn)]
fn bump(n: &mut i32) { *n += 2; }
fn lower(n: &mut u64) { *n -= 1u64; }
#[clippy::msrv = "1.82"]
fn old(n: &mut i32) { *n += 1; }
fn dynamic(n: &mut u32) { *n += std::process::id(); }
struct Counter(i32);
impl std::ops::AddAssign<i32> for Counter {
    fn add_assign(&mut self, rhs: i32) { self.0 += rhs; }
}
fn custom(n: &mut Counter) { *n += 2; }
fn extra(n: &mut i32) { *n += 1; println!("updated"); }
mod shadow {
    #[allow(non_camel_case_types)]
    struct i32;
    impl std::ops::AddAssign<u8> for i32 {
        fn add_assign(&mut self, _: u8) {}
    }
    fn overloaded(n: &mut i32) { *n += 1u8; }
}
fn main() {}
"""

if __name__ == "__main__":
    reversal(LINT, SOURCE, (2, 3), SOURCE.replace("deny(", "allow("),
             applicability="MachineApplicable")
