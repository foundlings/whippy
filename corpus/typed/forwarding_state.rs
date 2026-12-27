#![warn(clippy::redundant_closure)]
fn main() {
    let mut sum = 0_u8;
    let mut accumulate = |n| sum += n;
    Some(1_u8).map(|x| accumulate(x));
    let state = String::from("value");
    let captured = |n: u8| (n, state.len());
    let _ = Some(1).map(|x| captured(x));
    let indirect = std::sync::Arc::new(|n: u8| n);
    let _ = Some(1).map(|x| indirect(x));
    let pointer: unsafe fn(u8) -> u8 = identity;
    let _ = unsafe { Some(1).map(|x| pointer(x)) };
    let direct: fn(u8) -> u8 = identity;
    let _ = Some(1).map(|x| direct(x));
}
fn identity(x: u8) -> u8 { x }
