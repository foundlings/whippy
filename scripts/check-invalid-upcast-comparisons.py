"""Compare fixed-width widening bounds with the pinned Clippy driver."""
from collections import Counter
from pathlib import Path
import tempfile

from nagz_differential import Finding
from rule_controls import check, driver, edits, package, require

LINT = "clippy::invalid_upcast_comparisons"
SOURCE = """#![allow(dead_code)]
#![warn(clippy::invalid_upcast_comparisons)]
fn thresholds(a: u8, b: i8, threshold: u16) {
    let _ = (a as u16) > 255; // warning false
    let _ = (a as u16) >= 255;
    let _ = 256 > (a as u16); // warning true
    let _ = 255 > (a as u16);
    let _ = (a as i16) < 0; // warning false
    let _ = (a as i16) >= 0; // warning true
    let _ = 300 == a as u16; // warning false
    let _ = 300 != a as u16; // warning true
    let _ = (b as i16) < -128; // warning false
    let _ = (b as i16) <= -128;
    let _ = -128 <= b as i16; // warning true
    let _ = (a as i8) == -1;
    let _ = (a as u16) < threshold;
    let _ = (a as u16) == 10;
}
#[deny(clippy::invalid_upcast_comparisons)]
fn denied(value: i16) {
    let _ = value as i32 != 40_000; // error true
}
fn main() {}
"""


def expected(text):
    return Counter(
        Finding(LINT, "main.rs", number, line.index(" = ") + 4, mark.split()[0])
        for number, line in enumerate(text.splitlines(), 1)
        if (mark := line.partition("// ")[2]).startswith(("warning ", "error "))
    )


def truth(text, line):
    return text.splitlines()[line - 1].rsplit(" ", 1)[1]


def main():
    changed = SOURCE.replace("> 255; // warning false", "> 250;")
    with tempfile.TemporaryDirectory(dir="scratch") as folder:
        directory = Path(folder).resolve()
        root = package(directory)
        for text in (SOURCE, changed):
            result = driver(directory, text, {LINT})
            sites = Counter()
            for (site, message), count in result.items():
                if not message.endswith(f"always {truth(text, site.line)}"):
                    raise ValueError((site, message))
                sites[site] += count
            require("pinned Clippy", expected(text), sites)
        scanner_sites = lambda text: Counter({(site, ''): count for site, count in expected(text).items()})
        original = check(root, SOURCE, {LINT}, scanner_sites(SOURCE), clippy=True)
        edited = check(root, changed, {LINT}, scanner_sites(changed), clippy=True)
        for text, report in ((SOURCE, original), (changed, edited)):
            for diagnostic in report["diagnostics"]:
                if diagnostic["code"] == LINT and not diagnostic["message"].endswith(
                    f"always {truth(text, diagnostic['line'])}"
                ):
                    raise ValueError(diagnostic)
        edits(root, (SOURCE, original), (changed, edited), clippy=True)
    print("Pinned fixed-width comparison bounds, truth and served reversal matched.")


if __name__ == "__main__":
    main()
