"""Compare original Boolean receiver types before method adjustments."""
from collections import Counter
from pathlib import Path
from tempfile import TemporaryDirectory

from rule_controls import Finding, check, driver, edits, locations, package, require

LINT = "clippy::obfuscated_if_else"
SOURCE = """#![warn(clippy::obfuscated_if_else)]
fn controls(ready: &bool, value: bool) {
    let _ = ready.then_some(1).unwrap_or(0);
    let _ = value.then_some(1).unwrap_or(0);
    let _ = (&value).then_some(1).unwrap_or(0);
    let _ = (*ready).then_some(1).unwrap_or(0);
    let _ = ready.then(|| 1).unwrap_or(0);
    let _ = value.then(|| 1).unwrap_or(0);
    let _ = (&value).then(|| 1).unwrap_or(0);
    let _ = (*ready).then(|| 1).unwrap_or(0);
}
fn main() {}
"""

with TemporaryDirectory(dir="scratch") as temp:
    directory = Path(temp).resolve()
    root = package(directory)
    for level, severity in (("warn", "warning"), ("deny", "error")):
        source = SOURCE.replace("#![warn(", f"#![{level}(")
        changed = source.replace("ready.then_some", "(*ready).then_some")
        before = driver(directory, source, {LINT})
        after = driver(directory, changed, {LINT})
        wanted = Counter(Finding(LINT, "main.rs", line, 13, severity) for line in (4, 6, 8, 10))
        require("value receivers only", wanted, locations(before))
        wanted[Finding(LINT, "main.rs", 3, 13, severity)] += 1
        require("explicit dereference", wanted, locations(after))
        for clippy in (False, True):
            original = check(root, source, {LINT}, before, clippy=clippy)
            edited = check(root, changed, {LINT}, after, clippy=clippy)
            edits(root, (source, original), (changed, edited), (source, original), clippy=clippy)
    print("Boolean receiver controls and dereference reversal matched")
