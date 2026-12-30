"""Compare allocation diagnostics on custom AsRef string receivers."""
from collections import Counter
from pathlib import Path
import tempfile

from nagz_differential import require
from rule_controls import check, driver, edits, locations, package

LINT = "clippy::unnecessary_to_owned"
SOURCE = """#![warn(clippy::unnecessary_to_owned)]
#![allow(clippy::to_string_trait_impl, dead_code)]

#[derive(Clone, Copy)]
struct Label(&'static str);

impl AsRef<str> for Label {
    fn as_ref(&self) -> &str { self.0 }
}

impl ToString for Label {
    fn to_string(&self) -> String { self.0.to_owned() }
}

struct View;
impl View {
    fn take(&self, text: impl AsRef<str>) {
        println!("{}", text.as_ref());
    }
}

struct Inherent;
impl AsRef<str> for Inherent {
    fn as_ref(&self) -> &str { "borrowed" }
}
impl Inherent {
    fn to_string(&self) -> String { String::from("different") }
}

struct Bytes;
impl AsRef<[u8]> for Bytes {
    fn as_ref(&self) -> &[u8] { b"borrowed" }
}
impl ToString for Bytes {
    fn to_string(&self) -> String { String::from("different") }
}

fn shared(_: &str) {}
fn generic(_: impl AsRef<str>) {}

fn scan(label: Label, view: View) {
    let borrowed = &label;
    shared(&borrowed.to_string()); // borrow
    view.take(&borrowed.to_string()); // borrow
    generic(label.to_string()); // borrow
    let _ = label.to_string().split(':').next(); // borrow

    shared(&Inherent.to_string());
    generic(Bytes.to_string());
    let stored = Label("temporary").to_string();
    let escaping = stored.as_str();
    println!("{escaping}");
}

trait Erased {}
struct Wrapper<T>(T);
impl<T> Erased for Wrapper<T> {}

fn wrap<T>(value: T) -> Wrapper<T>
where
    T: AsRef<str>,
{
    Wrapper(value)
}

fn erased(label: Label) -> Box<dyn Erased> {
    Box::new(wrap(label.to_string())) // borrow
}

trait StringOnly {}
impl StringOnly for Wrapper<String> {}

fn constrained(label: Label) -> Box<dyn StringOnly> {
    Box::new(wrap(label.to_string()))
}

fn main() {}
"""


def expected_at(reference, source):
    expected = driver(reference, source, {LINT})
    actual = Counter(site.line for site in locations(expected).elements())
    marked = Counter(number for number, line in enumerate(source.splitlines(), 1)
                     if line.endswith("// borrow"))
    require("pinned custom string allocation lines", marked, actual)
    return expected


def main():
    edited = SOURCE.replace("shared(&borrowed.to_string()); // borrow",
                            "shared(borrowed.as_ref());")
    with tempfile.TemporaryDirectory(dir="scratch") as folder:
        reference = Path(folder).resolve()
        root = package(reference)
        expected = expected_at(reference, SOURCE)
        changed = expected_at(reference, edited)
        original = check(root, SOURCE, {LINT}, expected, messages=True, clippy=True)
        replacement = check(root, edited, {LINT}, changed, messages=True, clippy=True)
        edits(root, (SOURCE, original), (edited, replacement), clippy=True)


if __name__ == "__main__":
    main()
