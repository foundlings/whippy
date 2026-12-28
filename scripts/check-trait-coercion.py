"""Trait-level inference and fixed argument types must stay distinct."""
from collections import Counter
from pathlib import Path
import tempfile

from rule_controls import Finding, check, driver, edits, locations, package, require

SOURCE = r"""#![allow(dead_code)]
#![warn(clippy::explicit_auto_deref)]
trait Compare<Rhs: ?Sized> {
    fn inferred(&self, other: &Rhs);
    fn fixed(&self, other: &str);
    fn same(&self, other: &Self);
}
impl Compare<str> for str {
    fn inferred(&self, _: &str) {}
    fn fixed(&self, _: &str) {}
    fn same(&self, _: &Self) {}
}
fn take(_: &str) {}
fn generic<T: ?Sized>(_: &T) {}
fn forwarding(lhs: &str, rhs: &String) {
    let _ = lhs.partial_cmp(&**rhs);
    let _ = lhs.cmp(&**rhs);
    lhs.inferred(&**rhs);
    lhs.same(&**rhs);
    generic(&**rhs);
    lhs.fixed(&**rhs);
    take(&**rhs);
    let _: &str = &**rhs;
}
fn main() {}
"""
NAME = "clippy::explicit_auto_deref"
CHANGED = (SOURCE.replace("lhs.fixed(&**rhs)", "lhs.fixed(rhs)")
                 .replace("take(&**rhs)", "take(rhs)")
                 .replace("let _: &str = &**rhs;", "let _: &str = rhs;"))
POSITIVE = Counter(Finding(NAME, "main.rs", line, column, "warning")
                   for line, column in ((21, 15), (22, 10), (23, 19)))


with tempfile.TemporaryDirectory(dir="scratch") as directory:
    folder = Path(directory).resolve()
    root = package(folder)
    references = []
    for text, expected in [(SOURCE, POSITIVE), (CHANGED, Counter())]:
        result = driver(folder, text, [NAME])
        require("driver guards", expected, locations(result))
        references.append((text, result))
    scans = [(text, check(root, text, [NAME], result)) for text, result in references]
    edits(root, *scans)
    print("three fixed coercions and five inferred arguments matched through edits and reversal")
