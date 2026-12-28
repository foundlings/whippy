#![warn(clippy::redundant_closure)]
use std::vec as empty;

fn main() {
    let _: Option<Vec<u8>> = true.then(|| vec![]);
    let _: Vec<u8> = None.unwrap_or_else(|| std::vec![]);
    let _ = true.then(|| vec![1, 2]);
    let _ = true.then(|| vec![0; 3]);
    denied();
    allowed();
    expected();
    shadow();
}
#[deny(clippy::redundant_closure)]
fn denied() {
    let _: Option<Vec<u8>> = true.then(|| empty![]);
    let _: Option<Vec<u8>> = true.then(|| std::vec![]);
    let _: Option<Vec<u8>> = true.then(|| vec![/* empty */]);
    let _: Option<Vec<u8>> = true.then(|| vec![]);
}
#[allow(clippy::redundant_closure)]
fn allowed() {
    let _: Option<Vec<u8>> = true.then(|| vec![]);
}
#[expect(clippy::redundant_closure)]
fn expected() {
    let _: Option<Vec<u8>> = true.then(|| vec![]);
}
fn shadow() {
    macro_rules! vec { () => { 42 } }
    let _ = true.then(|| vec![]);
}
