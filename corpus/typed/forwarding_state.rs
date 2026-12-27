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

#[deny(clippy::redundant_closure)]
fn repeated() {
    let mut values = Vec::new();
    let mut push = |n| values.push(n);
    (0..3).for_each(|n| push(n));
    (3..6).for_each(|n| push(n));
    for n in 6..9 {
        Some(n).map(|n| push(n));
    }
    push(9);
}

struct Custom;
impl Custom {
    fn map(self, f: impl FnOnce(u8) -> usize) -> usize { f(1) }
}
fn boundaries() {
    let text = String::from("abc");
    let size = |n: u8| text.len() + usize::from(n);
    let _ = Custom.map(|x| size(x));
    let _ = Some(1).map(move |x| size(x));
    let owned = String::from("abc");
    let consume = move |n: u8| (owned, n);
    let _ = Some(1).map(|x| consume(x));
}
