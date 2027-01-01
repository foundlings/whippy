"""Compare handwritten underscore binding controls with Rust and Whippy."""
from collections import Counter
from pathlib import Path
import re
import tempfile

from rule_controls import Finding, check, driver, edits, locations, package, require

LINT = "clippy::used_underscore_binding"
SOURCE = Path("corpus/typed/used_underscore_binding.rs").read_text()
FIXED = SOURCE.replace("let _read = String::from", "let mut _read = String::from", 1).replace(
    '    _read.len(); //~ used_underscore_binding', '    _read = String::new();', 1)
REVERSED = SOURCE
UNKNOWN = "#![warn(clippy::used_underscore_binding)]\nfn unresolved() { _missing; }\nfn main() {}\n"


def expected(text, *, clippy_only=False):
    findings = Counter()
    for line_number, line in enumerate(text.splitlines(), 1):
        code, marker, annotation = line.partition("//~")
        if not marker:
            continue
        annotation = annotation.strip()
        if "used_underscore_binding" not in annotation:
            continue
        out_of_scope = annotation.startswith("clippy-only")
        if out_of_scope and not clippy_only:
            continue
        explicit = re.search(r"@([A-Za-z_][A-Za-z0-9_]*)", annotation)
        name = explicit.group(1) if explicit else re.search(
            r"(?<![A-Za-z0-9])_(?!_)[A-Za-z0-9_]*", code).group(0)
        column = (code.rindex(name) if explicit else code.index(name)) + 1
        level = "error" if annotation.startswith("ERROR") else "warning"
        findings[Finding(LINT, "main.rs", line_number, column, level)] += 1
    return findings


def pinned(folder, text):
    messages = driver(folder, text, {LINT})
    require("handwritten positive and excluded starts", expected(text, clippy_only=True),
            locations(messages))
    return messages


def checked(messages, text):
    wanted = expected(text)
    return Counter({(finding, message): count
                    for (finding, message), count in messages.items()
                    if finding in wanted})


with tempfile.TemporaryDirectory(dir="scratch") as directory:
    folder = Path(directory).resolve()
    root = package(folder)
    baseline = pinned(folder, SOURCE)
    fixed_driver = pinned(folder, FIXED)
    require("reviewed local and field count", 14, expected(SOURCE).total())
    require("one repaired local read", 13, expected(FIXED).total())
    reverse_driver = baseline
    for compat in (False, True):
        original = check(root, SOURCE, {LINT}, checked(baseline, SOURCE), clippy=compat)
        fixed = check(root, FIXED, {LINT}, checked(fixed_driver, FIXED), clippy=compat)
        reverse = check(root, REVERSED, {LINT}, checked(reverse_driver, REVERSED), clippy=compat)
        unresolved = check(root, UNKNOWN, {LINT}, Counter(), clippy=compat)
        if not any(gap["kind"] == "unanswered"
                   for gap in unresolved["configuration_gaps"]):
            raise ValueError("missing unresolved local evidence gap")
        edits(root, (SOURCE, original), (FIXED, fixed), (REVERSED, reverse), clippy=compat)
    print("Handwritten starts, negative controls, deny level, edit reversal and both profiles checked")
