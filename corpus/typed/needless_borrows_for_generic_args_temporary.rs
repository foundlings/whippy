#![allow(dead_code)]
#![warn(clippy::needless_borrows_for_generic_args)]

fn takes_text(_: impl AsRef<str>) {}
fn takes_bytes(_: impl AsRef<[u8]>) {}
fn takes_reference(_: &String) {}
fn paired<T: AsRef<str>>(_: T, _: T) {}

fn immediate_temporaries() {
    let _ = std::fs::write("x", &"bytes".to_string()); // hit
    takes_text(&String::new()); // hit
    takes_text(&"text".to_owned()); // hit
    takes_text(&"text".to_string()); // hit
    takes_bytes(&"bytes".to_string()); // hit
    let _ = std::fs::write::<_, &String>("x", &String::new()); // quiet
    let named = String::new();
    takes_text(&named); // quiet
    let _ = named;
    takes_reference(&String::new()); // quiet
    paired(&String::new(), &String::new()); // quiet
}

#[allow(clippy::needless_borrows_for_generic_args)]
fn locally_allowed() {
    takes_text(&String::new()); // quiet
}

#[expect(clippy::needless_borrows_for_generic_args)]
fn locally_expected() {
    takes_text(&String::new()); // quiet
}

fn main() {}
