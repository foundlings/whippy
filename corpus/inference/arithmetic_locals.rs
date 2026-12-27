#![deny(clippy::arithmetic_side_effects)]
#![allow(dead_code, clippy::identity_op, clippy::eq_op)]
const TEN: i32 = 10;
fn immutable(x: i32) {
    let one = 1;
    let zero = 0;
    let _ = 2 / one;
    let _ = 2 / zero;
    let _ = 3 / x;
    let start = 1_750_000_000_i64;
    let _ = start + 4 * 86_400;
    let ten = TEN + 1;
    let _ = x / ten;
}
fn not_evaluated(x: i32) {
    let one = 1;
    let copy = one;
    let _ = x + copy;
    let param = x;
    let _ = param + 2;
    let mut counter = 0;
    counter += 3;
    let (left, right) = (1, 2);
    let _ = left + right;
}
fn main() {}
#[test]
fn inside_a_test() {
    let mut seen = 0;
    seen += 4;
    let add = |v: i32| v + 5;
    let _ = add(1);
}
#[cfg(test)]
mod tests {
    fn helper(v: i32) -> i32 {
        v + 6
    }
}
