"""Compare direct Boolean comparison chains with original Clippy controls."""
from collections import Counter
import tempfile
from pathlib import Path

from rule_controls import check, driver, edits, locations, package, require
from nagz_differential import Finding

LINT = "clippy::obfuscated_if_else"
NAMES = {LINT}
UNRESOLVED_CALL = "unknown.then_some(1)"
SOURCE = r'''#![allow(dead_code, unused_variables, clippy::unit_arg, clippy::unnecessary_lazy_evaluations)]
#![warn(clippy::obfuscated_if_else)]
fn make() -> u8 { 1 }
struct BoolLike;
impl BoolLike { fn then_some(self, value: u8) -> Option<u8> { Some(value) } }
fn positives(value: u8) {
    let mut count = 0;
    (value == 1).then_some(7).unwrap_or(0);
    (value == 1).then(|| 7).unwrap_or(0);
    true.then_some(7).unwrap_or_else(|| 0);
    true.then_some(7).unwrap_or_else(make);
    true.then(|| 7).unwrap_or_else(|| 0);
    true.then_some(7).unwrap_or_default();
    true.then(|| 7).unwrap_or_default();
    true.then_some(count += 1).unwrap_or(());
    true.then_some(()).unwrap_or(count += 1);
}
fn negatives(value: u8) {
    let partial = (value == 1).then_some(7);
    partial.unwrap_or(0);
    BoolLike.then_some(7).unwrap_or(0);
}
#[allow(clippy::obfuscated_if_else)]
fn suppressed() { true.then_some(7).unwrap_or(0); }
'''

with tempfile.TemporaryDirectory(dir="scratch") as directory:
    folder = Path(directory).resolve()
    root = package(folder)
    expected = driver(folder, SOURCE, NAMES)
    wanted = Counter(Finding(LINT, "main.rs", line, 5, "warning")
                     for line in (8, 9, 10, 11, 12, 13, 14, 15, 16))
    require("original direct Boolean controls", wanted, locations(expected))
    for clippy in (False, True):
        clean = check(root, SOURCE, NAMES, expected, clippy=clippy)
        denied_source = SOURCE + "\n#[deny(clippy::obfuscated_if_else)]\nfn denied() { true.then_some(1).unwrap_or(0); }\n"
        denied_expected = driver(folder, denied_source, NAMES, options=("-D", LINT))
        if not any(site.level == "error" for site in locations(denied_expected)):
            raise ValueError("pinned deny control did not escalate")
        check(root, denied_source, NAMES, denied_expected, clippy=clippy, options=("-D", LINT))
        changed = SOURCE.replace("(value == 1).then_some(7).unwrap_or(0);",
                                 "if value == 1 { 7 } else { 0 };")
        edited_expected = driver(folder, changed, NAMES)
        edited = check(root, changed, NAMES, edited_expected, clippy=clippy)
        edits(root, (SOURCE, clean), (changed, edited), clippy=clippy)
        unresolved = SOURCE + "\nfn unresolved(unknown: Unknown) { unknown.then_some(1).unwrap_or(0); }\n"
        report = check(root, unresolved, NAMES, Counter(), clippy=clippy,
                       options=("--evidence",))
        start = unresolved.encode().index(UNRESOLVED_CALL.encode())
        ask = {"span": {"start": start, "end": start + len(UNRESOLVED_CALL.encode())},
               "want": {"standard_item": "bool_then_some"}}
        answers = [fact["answer"] for fact in report["evidence"]["main.rs"]
                   if fact["ask"] == ask]
        if answers != [{"unavailable": "unresolved"}]:
            raise ValueError(("unresolved standard Boolean method fact", ask, answers))
    print("direct Boolean comparisons, lazy fallbacks, exclusions and served reversal matched")
