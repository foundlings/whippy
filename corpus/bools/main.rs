#![allow(dead_code, unused_assignments, clippy::all)]
#![warn(clippy::bool_comparison, clippy::double_comparisons, clippy::needless_bitwise_bool, clippy::overly_complex_bool_expr, clippy::nonminimal_bool)]

fn flags(a: bool, b: bool, x: i32, y: i32) {
    let _ = a == false;
    let _ = a < b;
    let _ = a >= b;
    let _ = x == y || x < y;
    let _ = x <= y && x >= y;
    let _ = x == y || x >= y;
    let _ = a & !b;
    let _ = a & b;
    let _ = !a & b;
    let _ = a | (x < y);
    let _ = a || a && b;
    let _ = a && !a;
    let _ = a || b;
    let _ = a && true;
    let _ = !!a;
    let _ = !(!a && b);
    let _ = !(a && b);

    #[allow(clippy::bool_comparison)]
    let _ = a != false;
    #[allow(clippy::double_comparisons)]
    let _ = x == y || x > y;
    #[allow(clippy::needless_bitwise_bool)]
    let _ = a | !b;
    #[allow(clippy::overly_complex_bool_expr)]
    let _ = a && false;
    #[allow(clippy::nonminimal_bool)]
    let _ = !false;
    #[deny(clippy::bool_comparison)]
    let _ = false == b;
}

struct Switch(bool);

impl PartialEq<bool> for Switch {
    fn eq(&self, other: &bool) -> bool {
        self.0 == *other
    }
}

impl std::ops::Not for Switch {
    type Output = bool;
    fn not(self) -> bool {
        !self.0
    }
}

impl std::ops::BitAnd<bool> for Switch {
    type Output = bool;
    fn bitand(self, other: bool) -> bool {
        self.0 && other
    }
}

fn custom(a: Switch, b: Switch, flag: bool) {
    let _ = a == true;
    let _ = !!b;
    let _ = Switch(flag) & flag;
}

fn change(a: &mut bool, b: bool) -> bool {
    *a = b;
    !*a
}

fn mutate(mut a: bool, b: bool) {
    let _ = a & change(&mut a, b);
    let _ = a || { a = b; a && b };
    let _ = a && { a = b; !a };
}

fn main() {}
