#![allow(unused)]
pub enum Kind {
    A,
    B,
    C,
    D,
}

pub enum Shape {
    Point { x: u8 },
    Line(u8, u8),
    Name(String),
    Other(u8),
}

const ONE: u8 = 1;
const UNO: u8 = 1;

pub fn owners(kind: Kind) -> &'static str {
    match kind {
        Kind::A => "ledger",
        Kind::B => "ledger",
        Kind::C => "tax",
        Kind::D => "crm",
    }
}
pub fn across(kind: &Kind) -> u8 {
    match kind {
        Kind::A => 1,
        Kind::B => 2,
        Kind::C => 1,
        Kind::D => 3,
    }
}
pub fn wildcard(kind: Kind) -> u8 {
    match kind {
        Kind::A => 0,
        Kind::B => 1,
        _ => 0,
    }
}
pub fn blocked(x: u8) -> u8 {
    match x {
        ONE => 1,
        2..=9 => 2,
        _ if x > 20 => 3,
        UNO => 1,
        _ => 0,
    }
}
pub fn literals(x: u8) -> u8 {
    match x {
        1 => 5,
        2 => 5,
        3 => 6,
        4 => 6,
        _ => 0,
    }
}
pub fn same_bindings(shape: Shape) -> u8 {
    match shape {
        Shape::Line(a, _) => a,
        Shape::Other(a) => a,
        Shape::Point { x } => x,
        Shape::Name(a) => a.len() as u8,
    }
}
pub fn guarded(x: u8) -> u8 {
    match x {
        1 if x > 0 => 1,
        2 => 1,
        _ => 0,
    }
}
pub fn commented(kind: Kind) -> u8 {
    match kind {
        Kind::A => {
            // keeps its own reason
            1
        },
        Kind::B => {
            // and another
            1
        },
        _ => 0,
    }
}
pub fn different(x: u8) -> u8 {
    match x {
        1 => x + 1,
        2 => x + 2,
        _ => x,
    }
}
pub fn declaring(x: bool) {
    match x {
        true => {
            fn wrapper(value: ()) {
                value;
            }
        },
        false => {
            fn wrapper(value: ()) {
                value;
            }
        },
    }
}
