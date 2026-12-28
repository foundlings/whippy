"""Compare written string and character diagnostics with the pinned Clippy driver."""
from collections import Counter
from pathlib import Path
import tempfile

from nagz_differential import Finding, require
from rule_controls import check, driver, edits, locations, package

SOURCE = Path("corpus/strings/main.rs")
SITES = {
    "octal_escapes": [(5, 24), (5, 28), (6, 25), (46, 14)],
    "invisible_characters": [(9, 21)],
    "non_ascii_literal": [(9, 21), (11, 19), (27, 26)],
    "needless_raw_string_hashes": [(15, 18)],
    "needless_raw_strings": [(13, 21), (14, 17)],
    "byte_char_slices": [(17, 17), (18, 23)],
    "char_lit_as_u8": [(22, 21), (27, 26), (47, 13)],
}
NAMES = {f"clippy::{name}" for name in SITES}
EXPECTED = Counter(
    Finding(f"clippy::{name}", SOURCE.name, line, column,
            "error" if line in (9, 46, 47) and name != "non_ascii_literal" else "warning")
    for name, sites in SITES.items() for line, column in sites
)

with tempfile.TemporaryDirectory(dir="scratch") as directory:
    folder = Path(directory).resolve()
    root = package(folder)
    original = SOURCE.read_text()
    changed = original.replace(r'"x\071\06!"', '"replacement"').replace(
        "&[b'O', b'K']", 'b"OK"', 1)
    if original == changed:
        raise ValueError("controls did not change")
    reports = []
    for text, expected in (
        (original, EXPECTED),
        (changed, Counter({site: count for site, count in EXPECTED.items()
                           if site.line not in (5, 17)})),
    ):
        observed = driver(folder, text, NAMES)
        require("Clippy locations and levels", expected, locations(observed))
        reports.append((text, observed))
    for text, observed in reports:
        check(root, text, NAMES, observed, messages=True)
        check(root, text, NAMES, observed, messages=True, clippy=True)
    edits(root, original, changed)
    print("matched seven literal lints, including 16 original and 13 edited sites")
