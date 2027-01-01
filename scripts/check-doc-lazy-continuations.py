"""Compare consecutive list continuations with pinned Clippy."""
from collections import Counter
from pathlib import Path
from tempfile import TemporaryDirectory

from nagz_differential import Finding
from rule_controls import check, driver, edits, locations, package, require

LINT = "clippy::doc_lazy_continuation"
SOURCE = """#![warn(clippy::doc_lazy_continuation)]
/// - Line list item.
/// First line continuation.
/// Second line continuation.
/// Third line continuation.
///
/// Ordinary line prose.
///
/// - Indented item.
///   Correctly indented continuation.
///
/// ~~~text
/// - Fenced list.
/// Fenced continuation.
/// ~~~
pub fn line_docs() {}

/**
- Block list item.
First block continuation.
Second block continuation.
Third block continuation.

Ordinary block prose.

- Indented item.
  Correctly indented continuation.

~~~text
- Fenced list.
Fenced continuation.
~~~
*/
pub fn block_docs() {}

fn main() {}
"""
MARKERS = set(("First", "Second", "Third"))


def pinned(directory, source, level):
    severity = "error" if level == "deny" else "warning"
    expected = Counter()
    if level != "allow":
        for index, line in enumerate(source.splitlines(), 1):
            content = line.removeprefix("/// ")
            marker, _, _ = content.partition(" ")
            if marker in MARKERS:
                expected[Finding(LINT, "main.rs", index, len(line)-len(content)+1, severity)] += 1
    result = driver(directory, source, {LINT})
    require("pinned documentation starts and levels", expected, locations(result))
    return result


def main():
    with TemporaryDirectory() as temp:
        directory = Path(temp).resolve()
        inspected = package(directory)
        for level in ("warn", "deny", "allow"):
            source = SOURCE.replace("#![warn(", f"#![{level}(")
            oracle = pinned(directory, source, level)
            for clippy in (False, True):
                check(inspected, source, {LINT}, oracle, clippy=clippy)
        changed = SOURCE.replace("/// First line continuation.", "///   First line continuation.")
        changed = changed.replace("First block continuation.", "  First block continuation.")
        initial = pinned(directory, SOURCE, "warn")
        final = pinned(directory, changed, "warn")
        for clippy in (False, True):
            old = check(inspected, SOURCE, {LINT}, initial, clippy=clippy)
            new = check(inspected, changed, {LINT}, final, clippy=clippy)
            edits(inspected, (SOURCE, old), (changed, new), clippy=clippy)
    print("Line and block continuation controls and served reversals matched")


if __name__ == "__main__":
    main()
