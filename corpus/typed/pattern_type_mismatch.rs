#![warn(clippy::pattern_type_mismatch)]
#![allow(dead_code, clippy::never_loop)]
struct Packet<'a> { data: &'a Option<u8> }
enum Choice<'a> { Empty, SomeData(&'a Option<u8>), Other }
fn parameter((_x, _y): &(u8, u8)) {}
fn consume(_: impl FnOnce(&(u8, u8))) {}
fn sample(value: &Option<u8>, slot: &mut Option<u8>, packet: Packet, choice: &Choice) {
    match value { Some(_) => (), None => () }
    if let Some(_) = slot {}
    let Packet { data: Some(_) } = packet else { return };
    let (_x, _y) = &(1u8, 2u8);
    if let Choice::Empty | Choice::SomeData(_) = choice {}
    if let &Choice::Empty | &Choice::SomeData(Some(_)) = choice {}
    consume(|(_x, _y)| ());
    if let &Some(_) = value {}
    if let Some(_) = *value {}
    if let Some(_) = Some(7) {}
    let &(_a, _b) = &(3, 4);
    #[allow(clippy::pattern_type_mismatch)]
    if let Some(_) = value {}
}
#[deny(clippy::pattern_type_mismatch)]
fn denied(v: &Option<u8>) {
    while let Some(_) = v { break; }
}
fn main() {}
