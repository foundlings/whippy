"""Compare written manual_assert_eq controls with pinned Clippy and Whippy."""
from collections import Counter
from pathlib import Path
import tempfile

from nagz_differential import Finding
from project_edits import scan_groups
from rule_controls import check, driver, edits, package, require

LINT = "clippy::manual_assert_eq"
SOURCE = '''#![allow(dead_code, clippy::eq_op)]
#![warn(clippy::manual_assert_eq)]
#[derive(PartialEq)]
struct NoDebug(i32);
struct ConstValue(i32);
impl ConstValue { const fn value(&self) -> i32 { self.0 } }
const CONST_LEFT: ConstValue = ConstValue(1);
const CONST_RIGHT: ConstValue = ConstValue(2);
fn positive(value: i32, other: i32) {
    let no_debug_left = NoDebug(1);
    let no_debug_right = NoDebug(2);
    let bytes_left: &[u8] = b"a";
    let bytes_right: &[u8] = b"b";
    let raw_left: *const i32 = &value;
    let raw_right: *const i32 = &value;
    assert!(value == 4); // assert eq
    assert!(value != other); // assert ne
    debug_assert!(value == 4); // debug eq
    debug_assert!(value != other); // debug ne
    let text_left = String::from("a");
    let text_right = String::from("b");
    assert!(text_left.to_ascii_uppercase() == text_right.to_ascii_uppercase()); // runtime method eq
    debug_assert!(text_left.to_ascii_uppercase() != text_right.to_ascii_uppercase()); // runtime method ne
    assert!(CONST_LEFT.value() != CONST_RIGHT.value());
    assert!(same_package(value) == 4); // function eq
    assert!(same_package(value) != other_package(value)); // function ne
    assert!(req("^1") == req("^1")); // semver req eq
    assert!(calculate_hash(req("^1")) == calculate_hash(req("^1"))); // semver hash eq
    assert!(req("^1") != req("^2")); // semver req ne
    assert!(value > 4);
    assert!(value == 4, "details");
    assert!(value != 4 && value > 0);
    assert!(1 != 2);
    assert!(no_debug_left == no_debug_right);
    assert!(bytes_left == bytes_right);
    assert!(raw_left == raw_right);
}
const fn const_context() { assert!(1 == 1); }
macro_rules! custom_assert { ($condition:expr) => { let _ = $condition; }; }
fn custom_macro() { custom_assert!(1 == 1); }
fn same_package(value: i32) -> i32 { value }
fn other_package(value: i32) -> i32 { value }
#[derive(Debug, PartialEq, Eq, Hash)]
struct VersionReq(String);
fn req(value: &str) -> VersionReq { VersionReq(value.to_owned()) }
fn calculate_hash(value: impl std::hash::Hash) -> u64 {
    use std::hash::Hasher;
    let mut hasher = std::collections::hash_map::DefaultHasher::new();
    std::hash::Hash::hash(&value, &mut hasher);
    hasher.finish()
}
fn main() {}
'''


def expected(text, level):
    result = Counter()
    for number, line in enumerate(text.splitlines(), 1):
        marker = line.partition("// ")[2]
        if marker in {
            "assert eq", "assert ne", "function eq", "function ne",
            "semver req eq", "semver hash eq", "semver req ne",
            "runtime method eq",
        }:
            macro = "assert!"
        elif marker in {"debug eq", "debug ne", "runtime method ne"}:
            macro = "debug_assert!"
        else:
            continue
        if macro not in line:
            continue
        result[Finding(LINT, "main.rs", number, line.index(macro) + 1, level),
                f"used `{macro}` with an equality comparison"] += 1
    return result


def pinned(directory, source, level):
    suggestions = Counter()
    diagnostics = driver(directory, source, {LINT}, suggestions=suggestions)
    severity = "error" if level == "deny" else "warning"
    required = Counter() if level == "allow" else expected(source, severity)
    require("pinned manual_assert_eq", required, diagnostics)
    require("pinned two-edit groups", sum(required.values()), sum(suggestions.values()))
    for _, group in suggestions:
        assert len(group) == 2 and all(part[-1] == "MachineApplicable" for part in group)
    return diagnostics, suggestions


def scanned(root, source, oracle, clippy):
    diagnostics, suggestions = oracle
    report = check(root, source, {LINT}, diagnostics, messages=True, clippy=clippy)
    actual = Counter(
        (Finding(LINT, row["path"], row["line"], row["column"], row["severity"]), group)
        for row in report["diagnostics"] if row["code"] == LINT
        for group in scan_groups(row, lambda path: path)
    )
    require("manual_assert_eq two-edit groups", suggestions, actual)
    return report


def main():
    changed = SOURCE.replace("assert!(value == 4); // assert eq",
                             "assert_eq!(value, 4); // assert eq")
    changed = changed.replace("assert!(value != other); // assert ne",
                              "assert_ne!(value, other); // assert ne")
    changed = changed.replace(
        "assert!(text_left.to_ascii_uppercase() == text_right.to_ascii_uppercase()); // runtime method eq",
        "assert_eq!(text_left.to_ascii_uppercase(), text_right.to_ascii_uppercase()); // runtime method eq",
    )
    changed = changed.replace(
        "debug_assert!(text_left.to_ascii_uppercase() != text_right.to_ascii_uppercase()); // runtime method ne",
        "debug_assert_ne!(text_left.to_ascii_uppercase(), text_right.to_ascii_uppercase()); // runtime method ne",
    )
    with tempfile.TemporaryDirectory(dir="scratch") as folder:
        directory = Path(folder).resolve()
        root = package(directory)
        for level in ("warn", "deny", "allow"):
            source = SOURCE.replace("#![warn(", f"#![{level}(")
            oracle = pinned(directory, source, level)
            for clippy in (False, True):
                scanned(root, source, oracle, clippy)
        before = pinned(directory, SOURCE, "warn")
        after = pinned(directory, changed, "warn")
        for clippy in (False, True):
            original = scanned(root, SOURCE, before, clippy)
            edited = scanned(root, changed, after, clippy)
            edits(root, (SOURCE, original), (changed, edited), clippy=clippy)
    print("Written manual_assert_eq controls and served reversals matched.")


if __name__ == "__main__":
    main()
