"""Compare edition-sensitive owned iteration with both pinned Rust drivers."""
from collections import Counter
from pathlib import Path
import tempfile

from edit_observations import compare_served
from nagz_differential import require
from rule_controls import BINARY, check, driver, locations, package

NAMES = {"array_into_iter", "boxed_slice_into_iter"}
SOURCE = """#![allow(unused)]
#![warn(array_into_iter, boxed_slice_into_iter)]
struct Local;
impl Local { fn into_iter(self) -> Option<u8> { Some(7) } }
fn main() {
    let data = [2_u8, 3];
    let _ = data.into_iter(); // hit:array
    let borrowed = &data;
    let _ = borrowed.into_iter(); // clean:borrowed-array
    let slice: &[u8] = &data;
    let _ = slice.into_iter(); // clean:slice
    let boxed = Vec::from([4_u8, 5]).into_boxed_slice();
    let _ = boxed.into_iter(); // hit:boxed
    let other = Vec::from([4_u8, 5]).into_boxed_slice();
    let reference = &other;
    let _ = reference.into_iter(); // clean:borrowed-box
    let _ = IntoIterator::into_iter([1_u8]); // clean:ufcs
    let _ = Local.into_iter(); // clean:inherent
}
"""


def pinned_driver(folder, source, edition):
    pinned = driver(folder, source, NAMES, edition=edition)
    rustc = driver(folder, source, NAMES, edition=edition, compiler="rustc")
    require("pinned rustc and Clippy-driver", locations(pinned), locations(rustc))
    return pinned


def with_level(source, level):
    return source.replace("#![warn(", f"#![{level}(", 1)


def expect_source(source, edition):
    expected = {"array_into_iter": edition < 2021,
                "boxed_slice_into_iter": edition < 2024}
    attrs = ", ".join(name for name, active in expected.items() if active)
    if not attrs:
        return source.replace("#![warn(array_into_iter, boxed_slice_into_iter)]",
                              "#![allow(array_into_iter, boxed_slice_into_iter)]", 1)
    return source.replace("#![warn(array_into_iter, boxed_slice_into_iter)]",
                          f"#![expect({attrs})]", 1)


with tempfile.TemporaryDirectory(dir="scratch") as temporary:
    folder = Path(temporary).resolve()
    for edition in (2015, 2018, 2021, 2024):
        subdirectory = folder / str(edition)
        subdirectory.mkdir()
        root = package(subdirectory, edition=edition)
        cases = [(level, with_level(SOURCE, level),
                  "warning" if level == "warn" else "error" if level == "deny" else None)
                 for level in ("warn", "deny", "allow")]
        cases.append(("expect", expect_source(SOURCE, edition), None))
        for profile in ("native", "clippy"):
            for level, text, severity in cases:
                pinned = pinned_driver(folder, text, edition)
                expected = locations(pinned)
                if severity is None:
                    require((edition, level, "pinned no diagnostics"), Counter(), expected)
                else:
                    starts = Counter((site.lint, site.line, site.column)
                                     for site in expected.elements())
                    required = Counter()
                    if edition < 2021:
                        required[("array_into_iter", 7, 18)] += 1
                    if edition < 2024:
                        required[("boxed_slice_into_iter", 13, 19)] += 1
                    require((edition, level, "driver starts"), required, starts)
                    if any(site.level != severity for site in expected):
                        raise ValueError((edition, level, expected))
                report = check(root, text, NAMES, pinned,
                               clippy=profile == "clippy")
            original = with_level(SOURCE, "warn")
            edited = original.replace("data.into_iter()", "data.iter()", 1)
            original_pinned = pinned_driver(folder, original, edition)
            edited_pinned = pinned_driver(folder, edited, edition)
            original_report = check(root, original, NAMES, original_pinned,
                                    clippy=profile == "clippy")
            edited_report = check(root, edited, NAMES, edited_pinned,
                                  clippy=profile == "clippy")
            compare_served(BINARY, root, folder / f"cache-{edition}-{profile}",
                           root / "main.rs",
                           [(original, original_report), (edited, edited_report),
                            (original, original_report)],
                           clippy=profile == "clippy")
    print("Edition iteration levels and served reversals matched both profiles.", flush=True)
