"""Compare single-byte standard str pattern sites with pinned Clippy."""
from collections import Counter
from pathlib import Path
import tempfile

from nagz_differential import Finding
from rule_controls import check, driver, edits, package, require

LINT = "clippy::single_char_pattern"
MESSAGE = "single-character string constant used as pattern"
SOURCE = r'''#![warn(clippy::single_char_pattern)]
#![allow(dead_code, unused_must_use)]
fn pattern(text: &str, owned: String) {
    text.contains("a"); // warn
    text.splitn(2, r#"q"#); // warn
    text.replace("\n", "r"); // warn
    owned.find("\x31"); // warn
    text.split("é");
    text.split("🦀");
    text.starts_with("ab");
    text.strip_suffix("z");
    text.replace("ab", "z");
    text.split('z');
    let x = "x";
    text.find(x);
    const X: &str = "x";
    text.find(X);
}
struct Custom;
impl Custom { fn contains(&self, _: &str) -> bool { false } }
fn custom(value: Custom) { value.contains("a"); }
#[deny(clippy::single_char_pattern)]
fn denied(text: &str) { text.rsplit("d"); } // deny
#[allow(clippy::single_char_pattern)]
fn allowed(text: &str) { text.rsplit("x"); }
fn main() {}
'''


def expected(text):
    return Counter(
        (Finding(LINT, "main.rs", number,
                 line.index('r#"') + 1 if 'r#"' in line else line.index('"') + 1,
                 "error" if mark == "deny" else "warning"), MESSAGE)
        for number, line in enumerate(text.splitlines(), 1)
        if (mark := line.partition("// ")[2]) in {"warn", "deny"}
    )


def main():
    changed = SOURCE.replace('contains("a"); // warn', 'contains("ab");')
    with tempfile.TemporaryDirectory(dir="scratch") as folder:
        directory = Path(folder).resolve()
        root = package(directory)
        for text in (SOURCE, changed):
            require("pinned Clippy", expected(text), driver(directory, text, {LINT}))
        original = check(root, SOURCE, {LINT}, expected(SOURCE), messages=True, clippy=True)
        edited = check(root, changed, {LINT}, expected(changed), messages=True, clippy=True)
        edits(root, (SOURCE, original), (changed, edited), clippy=True)
    print("Pinned ASCII pattern sites, resolved receivers and served reversal matched.")


if __name__ == "__main__":
    main()
