#![warn(clippy::string_slice)]

use std::borrow::Cow;
use std::ops::{Index, Range};

fn controls(text: &str, owned: String, cow: Cow<'_, str>, start: usize, end: usize) {
    let _ = &"Ölkanne"[1..];
    let _ = &text[start..end];
    let _ = &owned[0..2];
    let _ = &cow[0..3];
    let _ = &text[..];
    let _ = &owned[..];

    let bytes = [0_u8, 1, 2, 3];
    let slice = &bytes[..];
    let _ = &bytes[0..2];
    let _ = &slice[1..];

    let custom = Custom("custom");
    let _ = &custom[0..2];
}

struct Custom(&'static str);

#[allow(clippy::string_slice)]
impl Index<Range<usize>> for Custom {
    type Output = str;

    fn index(&self, index: Range<usize>) -> &Self::Output {
        &self.0[index]
    }
}

#[allow(clippy::string_slice)]
fn allowed(text: &str) {
    let _ = &text[1..2];
}

fn main() {
    controls("sample", String::from("sample"), Cow::Borrowed("sample"), 1, 4);
    allowed("text");
}
