"""Compare ownership and reference diagnostics against the pinned Clippy driver."""
from collections import Counter
from pathlib import Path
import tempfile

from rule_controls import check, driver, edits, locations, package
from nagz_differential import Finding, require


CASES = {
    "implicit_clone": (
        "(text: String) -> String", "text.to_owned()", "text.clone()",
    ),
    "default_trait_access": (
        "() -> String", "Default::default()", "String::default()",
    ),
    "deref_addrof": (
        "(value: u16) -> u16", "*&value", "value",
    ),
    "borrow_deref_ref": (
        "(value: &u16) -> &u16", "&*value", "value",
    ),
    "needless_borrowed_reference": (
        "()", "let &ref value = &12; let _ = value;", "let value = &12; let _ = value;",
    ),
    "explicit_auto_deref": (
        "(value: &String) -> &str", "&**value", "value",
    ),
    "unnecessary_to_owned": (
        "(value: &str)", "take_str(&value.to_owned());", "take_str(value);",
    ),
    "cloned_ref_to_slice_refs": (
        "(value: &String)", "take_slice(&[value.clone()]);", "take_slice(std::slice::from_ref(value));",
    ),
}
NAMES = {f"clippy::{short}" for short in CASES}
COLUMNS = {
    "needless_borrowed_reference": len("let "),
    "unnecessary_to_owned": len("take_str("),
    "cloned_ref_to_slice_refs": len("take_slice("),
}


def control(edited):
    lines = ["#![allow(dead_code)]", "fn main() {}", "fn take_str(_: &str) {}",
             "fn take_slice(_: &[String]) {}"]
    expected = Counter()
    for short, (signature, flagged, clean) in CASES.items():
        name = f"clippy::{short}"
        for label, level in (("warn", "warning"), ("deny", "error"), ("allow", None),
                             ("negative", None)):
            directive = "warn" if label == "negative" else label
            body = clean if label == "negative" or edited and label == "warn" else flagged
            lines.extend([f"#[{directive}({name})]", f"fn {short}_{label}{signature} {{",
                          f"    {body}", "}"])
            if level is not None and body == flagged:
                expected[Finding(name, "main.rs", len(lines) - 1,
                                 5 + COLUMNS.get(short, 0), level)] += 1
    return "\n".join(lines) + "\n", expected


with tempfile.TemporaryDirectory(dir=Path("scratch").resolve()) as folder:
    path = Path(folder)
    root = package(path)
    original, original_expected = control(False)
    changed, changed_expected = control(True)
    original_reference = driver(path, original, NAMES)
    changed_reference = driver(path, changed, NAMES)
    require("pinned original Clippy locations", original_expected, locations(original_reference))
    require("pinned edited Clippy locations", changed_expected, locations(changed_reference))
    initial_report = check(root, original, NAMES, original_reference)
    edited_report = check(root, changed, NAMES, changed_reference)
    edits(root, (original, initial_report), (changed, edited_report))
    print(f"Matched {sum(original_expected.values())} original and {sum(changed_expected.values())} "
          "edited Clippy diagnostics and complete served reports through reversal.")
