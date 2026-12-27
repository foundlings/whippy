#![allow(unused, dead_code)]
pub struct Big([u8; 512]);

pub enum Lopsided {
    Small(u8),
    Large([u8; 512]),
}
pub enum Balanced {
    One([u8; 512]),
    Two([u8; 512]),
}
enum Named {
    Empty,
    Holds { big: Big, extra: u64 },
}
pub enum Boxed {
    Small(u8),
    Large(Box<[u8; 512]>),
}
pub enum Vectors {
    Small,
    Large(Vec<[u8; 512]>),
}
pub enum Edge {
    Small,
    Large([u8; 199]),
}
pub enum Over {
    Small,
    Large([u8; 202]),
}
pub enum Generic<T> {
    Small,
    Large(T, [u8; 512]),
}
pub enum Single {
    Only([u8; 512]),
}
#[derive(Clone)]
pub enum Derived {
    Small,
    Large([u8; 4000]),
}
/// A documented enum is reported at its first line of code.
pub enum Documented {
    Small,
    Large([u8; 4000]),
}
