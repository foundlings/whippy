"""Check marked local format wrappers against the pinned driver."""
from collections import Counter
from pathlib import Path
from tempfile import TemporaryDirectory

from rule_controls import Finding, check, driver, edits, locations, package, require

LINT = "clippy::format_in_format_args"
SOURCE = Path("corpus/typed/fmt_tag.rs").read_text()

with TemporaryDirectory(dir="scratch") as temp:
    folder = Path(temp).resolve()
    root = package(folder)
    for level, severity in (("warn", "warning"), ("deny", "error")):
        source = SOURCE.replace("#![warn(", f"#![{level}(")
        changed = source.replace('format!("failed at {}", 1)', 'format_args!("failed at {}", 1)')
        before = driver(folder, source, {LINT})
        after = driver(folder, changed, {LINT})
        wanted = Counter(Finding(LINT, "main.rs", line, 5, severity) for line in range(14, 19))
        require("marked wrappers", wanted, locations(before))
        del wanted[Finding(LINT, "main.rs", 14, 5, severity)]
        require("four retained wrappers", wanted, locations(after))
        for clippy in (False, True):
            report = check(root, source, {LINT}, before, clippy=clippy)
            edited = check(root, changed, {LINT}, after, clippy=clippy)
            edits(root, (source, report), (changed, edited), (source, report), clippy=clippy)
    print("Marked wrapper locations, exclusions and reversals matched")
