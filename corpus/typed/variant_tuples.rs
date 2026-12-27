#![warn(clippy::large_enum_variant)]
#![allow(dead_code)]
enum Payload<T> {
    Empty,
    Data((T, [u8; 201])),
}
#[deny(clippy::large_enum_variant)]
enum Nested<T> {
    Short([u8; 10]),
    Long(([u8; 100], (T, [u8; 111]))),
}
enum Threshold<T> {
    Empty,
    Data((T, [u8; 200])),
}
enum Balanced<T> {
    First((T, [u8; 512])),
    Second([u8; 510]),
}
enum Concrete {
    Empty,
    Data((u8, [u8; 200])),
}
enum Unknown<T> {
    Empty,
    Data((T, T)),
}
fn main() {}
