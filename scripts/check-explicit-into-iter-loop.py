"""Compare direct standard IntoIterator loops with pinned Clippy and served scans."""
from collections import Counter
from pathlib import Path
from tempfile import TemporaryDirectory

from nagz_differential import require
from rule_controls import check, driver, locations, package

NAME = "clippy::explicit_into_iter_loop"
NAMES = {NAME}
SOURCE = '''#![allow(unused, clippy::all)]
#![warn(clippy::explicit_into_iter_loop)]
struct T;
impl IntoIterator for &T {
    type Item = ();
    type IntoIter = std::iter::Empty<()>;
    fn into_iter(self) -> Self::IntoIter { std::iter::empty() }
}
fn inspect<T>(iterator: &T) where for<'a> &'a T: IntoIterator<Item = &'a String> {
    for _ in iterator.into_iter() {}
}
fn run() {
    let mut value = T;
    for _ in value.into_iter() {}
    let shared = &value;
    for _ in shared.into_iter() {}
    let shared_ref = &&value;
    for _ in shared_ref.into_iter() {}
    let mutable = &mut value;
    for _ in mutable.into_iter() {}
}
struct U;
impl IntoIterator for &mut U {
    type Item = ();
    type IntoIter = std::iter::Empty<()>;
    fn into_iter(self) -> Self::IntoIter { std::iter::empty() }
}
fn mutable_case() {
    let mut value = U;
    for _ in value.into_iter() {}
    let mutable = &mut value;
    for _ in mutable.into_iter() {}
}
struct Custom;
impl Custom { fn into_iter(self) -> std::iter::Empty<()> { std::iter::empty() } }
fn excluded(value: Custom) { for _ in value.into_iter() {} }
'''


def main():
    with TemporaryDirectory(prefix="whippy-explicit-into-iter-loop-", dir="scratch") as temporary:
        folder = Path(temporary).resolve()
        root = package(folder)
        for level in ("warn", "deny", "allow"):
            source = SOURCE.replace("#![warn(clippy::explicit_into_iter_loop)]",
                                    f"#![{level}(clippy::explicit_into_iter_loop)]", 1)
            reference = driver(folder, source, NAMES)
            observed = locations(reference)
            expected = Counter()
            if level != "allow":
                severity = "warning" if level == "warn" else "error"
                expected = Counter({(line, severity): 1 for line in (10, 14, 16, 20, 40, 42)})
            actual = Counter((site.line, site.level) for site in observed.elements())
            require((level, "pinned primary locations"), expected, actual)
            check(root, source, NAMES, reference)
    print("Explicit IntoIterator loop levels and primary locations matched.")


if __name__ == "__main__":
    main()
