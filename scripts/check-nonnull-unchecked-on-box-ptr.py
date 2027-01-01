"""Compare resolved NonNull and Box conversion controls with pinned Clippy."""
from collections import Counter
from pathlib import Path
from tempfile import TemporaryDirectory

from nagz_differential import Finding
from rule_controls import check, driver, edits, locations, package, require

LINT = "clippy::nonnull_unchecked_on_box_ptr"
SOURCE = """#![warn(clippy::nonnull_unchecked_on_box_ptr)]
use std::ptr::NonNull;

struct FakeNonNull;
impl FakeNonNull {
    fn new_unchecked(_: *mut i32) -> Self { Self }
}

pub fn standard() {
    let _ = unsafe { NonNull::new_unchecked(Box::into_raw(Box::new(1))) };
}

pub fn custom() {
    let _ = FakeNonNull::new_unchecked(Box::into_raw(Box::new(1)));
}

pub fn aliases() {
    use std::boxed::Box as Owned;
    use std::ptr::NonNull as Pointer;
    let _ = unsafe { Pointer::new_unchecked(Owned::into_raw(Owned::new(1))) };
}

pub fn custom_inner() {
    struct Fake;
    impl Fake {
        fn into_raw(_: Box<i32>) -> *mut i32 {
            std::ptr::null_mut()
        }
    }
    let _ = unsafe { NonNull::new_unchecked(Fake::into_raw(Box::new(1))) };
}
"""
SOURCE += "\nfn main() {}\n"


def pinned(folder, source, sites, severity):
    observed = driver(folder, source, {LINT})
    expected = Counter(Finding(LINT, "main.rs", line, column, severity)
                       for line, column in sites)
    require("pinned conversion diagnostic locations", expected, locations(observed))
    return observed


def main():
    with TemporaryDirectory() as temporary:
        folder = Path(temporary).resolve()
        root = package(folder)
        sites = ((10, 13), (20, 13))
        for level, severity in (("warn", "warning"), ("deny", "error"), ("allow", "warning")):
            text = SOURCE.replace("#![warn(", f"#![{level}(")
            expected = pinned(folder, text, sites if level != "allow" else (), severity)
            for compat in (False, True):
                check(root, text, {LINT}, expected, clippy=compat)
        original = "unsafe { NonNull::new_unchecked(Box::into_raw(Box::new(1))) }"
        custom = "unsafe { FakeNonNull::new_unchecked(Box::into_raw(Box::new(1))) }"
        changed = SOURCE.replace(original, custom)
        assert SOURCE.count(original) == 1
        before = pinned(folder, SOURCE, sites, "warning")
        after = pinned(folder, changed, sites[1:], "warning")
        for compat in (False, True):
            initial = check(root, SOURCE, {LINT}, before, clippy=compat)
            final = check(root, changed, {LINT}, after, clippy=compat)
            edits(root, (SOURCE, initial), (changed, final), clippy=compat)
    print("Standard conversions, aliases, custom functions and served reversals matched")


if __name__ == "__main__":
    main()
