"""Compare Option branch diagnostics and served edits with pinned Clippy."""
from collections import Counter
import json
from pathlib import Path
import subprocess
from tempfile import TemporaryDirectory

from rule_controls import check, driver, edits, package, require

LINT = "clippy::if_then_some_else_none"
SOURCE = '#![allow(dead_code)]\n#![warn(clippy::if_then_some_else_none)]\n\nfn direct(flag: bool, count: usize) -> Option<usize> {\n    if flag { Some(count) } else { None }\n}\nfn side_effect(flag: bool, count: &mut usize) -> Option<usize> {\n    if flag { *count += 1; Some(*count) } else { None }\n}\nfn chain(first: bool, second: bool) -> Option<usize> {\n    if first { Some(1) } else if second { Some(2) } else { None }\n}\nfn early(flag: bool, possible: Option<usize>) -> Option<usize> {\n    if flag { Some(possible?) } else { None }\n}\nfn other_branch_effect(flag: bool) -> Option<usize> {\n    if flag { Some(1) } else { eprintln!("remaining"); None }\n}\nconst fn frozen(flag: bool) -> Option<usize> {\n    if flag { Some(1) } else { None }\n}\nmod custom {\n    enum Payload { Some(u8), None }\n    use Payload::{None, Some};\n    fn direct(flag: bool) -> Payload {\n        if flag { Some(1) } else { None }\n    }\n}\n\n#[clippy::msrv = "1.49"]\nfn old(flag: bool) -> Option<usize> {\n    if flag { Some(1) } else { None }\n}\nasync fn value() -> usize { 1 }\nasync fn pending(flag: bool) -> Option<usize> {\n    if flag { Some(value().await) } else { None }\n}\n\nfn main() {}\n'
SPANS = [(5, 5, 5, 42), (8, 5, 8, 56)]
BEFORE = "if flag { Some(count) } else { None }"
AFTER = "flag.then_some(count)"


def reference(folder, source, names, expected):
    observations = driver(folder, source, names)
    execute = subprocess.run(
        ["clippy-driver", "--edition=2024", "--emit=metadata", "--error-format=json",
         "--out-dir", folder, folder / "main.rs"],
        capture_output=True, text=True, timeout=45,
    )
    spans = Counter(
        (span["line_start"], span["column_start"], span["line_end"], span["column_end"])
        for record in map(json.loads, execute.stderr.splitlines())
        if (record.get("code") or {}).get("code") in names
        for span in record["spans"] if span["is_primary"]
    )
    require("pinned Clippy full primary spans", expected, spans)
    return observations


def scan(root, source, names, oracle, expected, clippy):
    report = check(root, source, names, oracle, clippy=clippy)
    spans = Counter(
        (span["line"], span["column"], span["end_line"], span["end_column"])
        for row in report["diagnostics"] if row["code"] in names
        for span in row.get("primary_spans", ())
    )
    require("Whippy full primary spans", expected, spans)
    return report


def main():
    names = {LINT}
    text = SOURCE
    positive = Counter(SPANS)
    changed = text.replace(BEFORE, AFTER, 1)
    assert changed != text
    changed_spans = positive - Counter([SPANS[0]])
    with TemporaryDirectory(dir="scratch") as temporary:
        folder = Path(temporary).resolve()
        root = package(folder)
        changed_oracle = reference(folder, changed, names, changed_spans)
        for level in ("warn", "deny", "allow"):
            source = text.replace("#![warn(", f"#![{level}(")
            expected = Counter() if level == "allow" else positive
            oracle = reference(folder, source, names, expected)
            for clippy in (False, True):
                report = scan(root, source, names, oracle, expected, clippy)
                if level == "warn":
                    report_after = scan(root, changed, names, changed_oracle, changed_spans, clippy)
                    edits(root, (source, report), (changed, report_after), clippy=clippy)


if __name__ == "__main__":
    main()
