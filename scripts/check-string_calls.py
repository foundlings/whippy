"""Compare directly written string operations with the pinned Clippy driver."""
from collections import Counter
from pathlib import Path
from tempfile import TemporaryDirectory

from nagz_differential import Finding, require
from rule_controls import check, driver, edits, locations, package

CASES = (
    ("needless_as_bytes", 'let _ = value.as_bytes().len();', 'value.as_bytes', 'let _ = Fake.as_bytes().len();'),
    ("redundant_as_str", 'let _ = owned.as_str().as_bytes();', 'as_str', 'let _ = owned.as_str().trim();'),
    ("single_char_add_str", 'owned.push_str("λ");', 'owned', 'owned.push_str("λλ");'),
    ("string_extend_chars", 'owned.extend(value.chars());', 'owned', 'owned.extend(Fake.chars());'),
    ("string_from_utf8_as_bytes", 'let _ = core::str::from_utf8(&value.as_bytes()[0..2]);', 'core::str', 'let _ = fake::from_utf8(&value.as_bytes()[0..2]);'),
    ("sliced_string_as_bytes", 'let _ = owned[..2].as_bytes();', 'owned', 'let _ = owned[..].as_bytes();'),
    ("trim_split_whitespace", 'let _ = value.trim_start().split_whitespace();', 'trim_start', 'let _ = Fake.trim_start().split_whitespace();'),
    ("repeat_once", 'let _ = owned.repeat(1);', 'owned', 'let _ = owned.repeat(2);'),
    ("manual_str_repeat", 'let _: String = core::iter::repeat(value).take(2).collect();', 'core::iter', 'let _: String = fake::repeat(value).take(2).collect();'),
)
NAMES = {f"clippy::{name}" for name, *_ in CASES}
PREAMBLE = """#![allow(dead_code, unused_mut, unused_variables)]
struct Fake;
impl Fake {
    fn as_bytes(self) -> &'static [u8] { &[] }
    fn chars(self) -> impl Iterator<Item = char> { "fake".chars() }
    fn trim_start(self) -> Self { self }
    fn split_whitespace(self) {}
}
mod fake {
    pub fn from_utf8(_: &[u8]) {}
    pub fn repeat<T: Clone>(x: T) -> impl Iterator<Item = T> { core::iter::repeat(x) }
}
fn main() {}
"""


def source(changed):
    lines = PREAMBLE.splitlines()
    expected = Counter()
    for name, positive, anchor, negative in CASES:
        lint = f"clippy::{name}"
        for mode, level, body in (
            ("warn", "warning", negative if changed else positive),
            ("deny", "error", positive if changed else negative),
            ("allow", None, positive),
            ("warn", None, negative),
        ):
            lines.append(f"#[{mode}({lint})]")
            lines.append(f"fn {name}_{len(lines)}(value: &str, mut owned: String) {{")
            lines.append(f"    {body}")
            if level is not None and body == positive:
                expected[Finding(lint, "main.rs", len(lines), lines[-1].index(anchor) + 1, level)] += 1
            lines.append("}")
    return "\n".join(lines) + "\n", expected


def main():
    with TemporaryDirectory(prefix="whippy-string-calls-") as temporary:
        directory = Path(temporary)
        root = package(directory)
        snapshots = []
        for changed in (False, True):
            text, expected = source(changed)
            reference = driver(directory, text, NAMES)
            require("pinned driver sites and levels", expected, locations(reference))
            snapshots.append((text, check(root, text, NAMES, reference)))
        edits(root, *snapshots)
    print("Nine string lint sites match across suppression, escalation, edits and reversal.")


if __name__ == "__main__":
    main()
