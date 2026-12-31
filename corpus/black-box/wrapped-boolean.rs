#![allow(dead_code, clippy::needless_return)]
fn maybe(open: bool) -> Option<bool> {
    if open { return Some(false); }
    Some(true)
}
fn response(left: u8, right: u8) -> Result<bool, ()> {
    let reserve = right > 2;
    if left < right && reserve { return Ok(true); }
    Ok(false)
}
struct Wrapper(bool);
fn local(open: bool) -> Wrapper {
    if open { return Wrapper(true); }
    Wrapper(false)
}
fn noisy(open: bool) -> bool { println!("checked"); open }
fn impure(open: bool) -> bool {
    if open { return noisy(true); }
    noisy(false)
}
fn equal(open: bool) -> Option<bool> {
    if open { return Some(true); }
    Some(true)
}
fn mismatched(open: bool) -> Result<bool, bool> {
    if open { return Err(true); }
    Ok(false)
}
fn earlier(bound: bool, active: bool) -> Option<bool> {
    if bound { return Some(false); }
    if active { return Some(true); }
    Some(false)
}
fn comment(active: bool) -> Option<bool> {
    if active { return Some(true); }
    // This comment must survive simplification.
    Some(false)
}
fn main() {}
