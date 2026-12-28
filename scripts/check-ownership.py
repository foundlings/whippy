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
    argument = "&value" if edited else "&*value"
    lines.extend(["#[warn(clippy::explicit_auto_deref)]",
                  "fn explicit_auto_deref_call(value: String) {",
                  f"    take_str({argument});", "}"])
    if not edited:
        expected[Finding("clippy::explicit_auto_deref", "main.rs", len(lines) - 1,
                         14, "warning")] += 1
    lines.extend("""
#[warn(clippy::implicit_clone, clippy::default_trait_access, clippy::cloned_ref_to_slice_refs)]
mod lookalikes {
    struct Label;
    impl Label {
        fn to_owned(&self) -> Self { Self }
        fn clone(&self) -> Self { Self }
    }
    trait Default {
        fn default() -> Self;
    }
    impl Default for Label {
        fn default() -> Self { Self }
    }
    fn construct(value: Label) {
        let _: Label = Default::default();
        let _: Label = value.to_owned();
        let _ = &[value.clone()];
    }
}
fn borrowed_places(value: &u16, text: String) {
    let _: [u16; 1] = *&[1];
    let _ = &mut &*value;
    let &mut ref mut replaced = &mut 1;
    *replaced = 2;
    let _ = &*text;
    let _ = &mut [text.clone()];
}
#[derive(Clone)]
struct Measurement(u32);
fn runtime_measurement() -> u32 { 3 }
fn owned_temporary() {
    let _ = &[Measurement(runtime_measurement()).clone()];
}
fn needed_conversion(value: &str) -> String { value.to_owned() }
""".strip().splitlines())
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
