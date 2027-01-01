"""Compare authored primitive division and remainder with the pinned driver."""
from collections import Counter
from pathlib import Path
from tempfile import TemporaryDirectory

from rule_controls import check, driver, edits, locations, package, primary_ranges, require

LINT = "clippy::integer_division_remainder_used"
NAMES = {LINT}
SOURCE = """#![warn(clippy::integer_division_remainder_used)]
struct Wrapped(u32);
impl std::ops::Div for Wrapped {
    type Output = Self;
    fn div(self, _: Self) -> Self { self }
}
macro_rules! quotient {
    ($value:expr, $divisor:expr) => { $value / $divisor }; // expanded
}
fn main() {
    let a = 24i32;
    let b = 6i32;
    let _ = a / b; // written
    let _ = (&a % &b); // written
    let mut c = 24u32;
    c /= &6u32; // written
    c %= 5u32; // written
    let _ = c;
    let _ = 12.0 / 3.0;
    let _ = Wrapped(6) / Wrapped(3);
    let _ = quotient!(a, b);
    #[allow(clippy::integer_division_remainder_used)]
    let _ = a % b;
}
"""
EDITED = SOURCE.replace("let _ = a / b; // written", "let _ = a + b;")


def oracle(directory, source, level):
    ranges = Counter()
    findings = driver(directory, source, NAMES, primary_ranges=ranges)
    lines = source.splitlines()
    expanded = {site for site in locations(findings) if lines[site.line - 1].endswith("// expanded")}
    require("pinned expansion count", 0 if level == "allow" else 1, len(expanded))
    scoped = Counter({key: count for key, count in findings.items() if key[0] not in expanded})
    expected = Counter(
        (number, "warning" if level == "warn" else "error")
        for number, line in enumerate(lines, 1)
        if level != "allow" and line.endswith("// written")
    )
    require("pinned written sites", expected,
            Counter((s.line, s.level) for s in locations(scoped).elements()))
    return scoped, Counter({key: count for key, count in ranges.items() if key[0] not in expanded})


def scan(root, source, expected, *, clippy):
    messages, ranges = expected
    report = check(root, source, NAMES, messages, clippy=clippy, messages=True)
    require("complete primary ranges", ranges, primary_ranges(report, NAMES))
    return source, report


def main():
    with TemporaryDirectory(dir="scratch") as temporary:
        directory = Path(temporary).resolve()
        root = package(directory)
        for level in ("warn", "deny", "allow"):
            original = SOURCE.replace("#![warn(", f"#![{level}(", 1)
            expected = oracle(directory, original, level)
            for clippy in (False, True):
                first = scan(root, original, expected, clippy=clippy)
                if level == "warn":
                    second = scan(root, EDITED, oracle(directory, EDITED, level), clippy=clippy)
                    edits(root, first, second, clippy=clippy)
    print("Written integer division and remainder spans, messages, levels and served reversal matched.")


if __name__ == "__main__":
    main()
