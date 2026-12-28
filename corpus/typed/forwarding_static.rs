#![allow(dead_code)]
#![warn(clippy::redundant_closure)]
fn text() -> Option<&'static str> { Some("fallback") }
fn byte() -> Option<&'static u8> { Some(&1) }
fn binding() {
    let value: Option<&'static str> = None;
    let _ = value.or_else(|| text());
    let _ = value.as_deref().or_else(|| text());
}
#[deny(clippy::redundant_closure)]
fn parameter(value: Option<&'static u8>) {
    let _ = value.or_else(|| byte());
}
fn short<'a>(value: Option<&'a str>) {
    let _ = value.or_else(|| text());
}
fn borrowed(value: Option<String>) {
    let _ = value.as_deref().or_else(|| text());
}
#[allow(clippy::redundant_closure)]
fn quiet(value: Option<&'static str>) {
    let _ = value.or_else(|| text());
}
struct Other;
impl Other {
    fn or_else(self, f: impl FnOnce() -> Option<&'static str>) { let _ = f(); }
}
fn custom(value: Other) {
    value.or_else(|| text());
}
fn main() {}
