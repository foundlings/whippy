"""Require the specific Cow lint and preserve ordinary implicit clone diagnostics."""
from collections import Counter
from pathlib import Path
import tempfile

from rule_controls import Finding, check, driver, edits, locations, package, require

SOURCE = r"""#![allow(dead_code)]
#![warn(clippy::suspicious_to_owned, clippy::implicit_clone)]
use std::borrow::Cow;
type Text<'a> = Cow<'a, str>;
fn calls(text: Cow<'_, str>, alias: Text<'_>, data: &Cow<'_, [u8]>, word: String) {
    let _ = text.to_owned();
    let _ = alias.to_owned();
    let _ = data.to_owned();
    let _ = word.to_owned();
    let _ = text.clone();
    let _ = alias.into_owned();
    let _ = data.clone();
}
#[allow(clippy::suspicious_to_owned)]
fn allowed(value: Cow<'_, str>) {
    let _ = value.to_owned();
}
#[deny(clippy::suspicious_to_owned)]
fn denied(value: Cow<'_, str>) {
    let _ = value.to_owned();
}
struct Custom;
impl Custom {
    fn to_owned(&self) -> Cow<'static, str> { Cow::Borrowed("data") }
}
fn custom(value: Custom) {
    let _ = value.to_owned();
}
fn main() {}
"""
COW = "clippy::suspicious_to_owned"
IMPLICIT = "clippy::implicit_clone"
NAMES = [COW, IMPLICIT]


def controls(changed):
    text = SOURCE
    sites = Counter([Finding(IMPLICIT, "main.rs", 9, 13, "warning")])
    if changed:
        for value in ("text", "alias", "data"):
            text = text.replace(f"{value}.to_owned()", f"{value}.clone()")
        text = text.replace("fn denied(value: Cow<'_, str>) {\n    let _ = value.to_owned();",
                            "fn denied(value: Cow<'_, str>) {\n    let _ = value.into_owned();")
    else:
        sites.update(Finding(COW, "main.rs", line, 13, "warning") for line in (6, 7, 8))
        sites[Finding(COW, "main.rs", 20, 13, "error")] += 1
    return text, sites


with tempfile.TemporaryDirectory(dir="scratch") as directory:
    folder = Path(directory).resolve()
    root = package(folder)
    references = []
    for changed in (False, True):
        text, expected = controls(changed)
        result = driver(folder, text, NAMES)
        require("driver guards", expected, locations(result))
        references.append((text, result))
    scans = [(text, check(root, text, NAMES, result)) for text, result in references]
    edits(root, *scans)
    print("four Cow diagnostics and one implicit clone matched through edits and reversal")
