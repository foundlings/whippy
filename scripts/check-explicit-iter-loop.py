"""Compare explicit iteration diagnostics and served edits with pinned Clippy."""
from collections import Counter
import json
from pathlib import Path
import subprocess
from tempfile import TemporaryDirectory

from rule_controls import check, driver, edits, package, require

LINT = "clippy::explicit_iter_loop"
SOURCE = '#![allow(dead_code)]\n#![warn(clippy::explicit_iter_loop)]\n\nfn standard(mut values: Vec<u8>, array: [u8; 34]) {\n    for value in values.iter() { let _ = value; }\n    for value in values.iter_mut() { let _ = value; }\n    let shared = &values;\n    for value in shared.iter() { let _ = value; }\n    let borrowed = &mut values;\n    for value in borrowed.iter_mut() { let _ = value; }\n    for value in array.iter() { let _ = value; }\n    for value in &values { let _ = value; }\n    let _ = values.iter().count();\n}\n\nstruct Custom(Vec<u8>);\nimpl Custom {\n    fn iter(&self) -> std::slice::Iter<\'_, u8> { self.0.iter() }\n}\nfn custom(values: Custom) {\n    for value in values.iter() { let _ = value; }\n}\n\n#[clippy::msrv = "1.46"]\nfn old_array(array: [u8; 34]) {\n    for value in array.iter() { let _ = value; }\n}\n\nfn main() {}\n\n#[clippy::msrv = "1.46"]\nfn small_array(array: [u8; 32]) {\n    for value in array.iter() { let _ = value; }\n}\n#[clippy::msrv = "1.47"]\nfn longer_array(array: [u8; 33]) {\n    for value in array.iter() { let _ = value; }\n}\n'
SPANS = [(5, 18, 5, 31), (6, 18, 6, 35), (8, 18, 8, 31), (11, 18, 11, 30), (33, 18, 33, 30), (37, 18, 37, 30)]
BEFORE = "for value in values.iter()"
AFTER = "for value in &values"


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
        no_override = text.replace("#![warn(clippy::explicit_iter_loop)]", "")
        quiet = reference(folder, no_override, names, Counter())
        for clippy in (False, True):
            scan(root, no_override, names, quiet, Counter(), clippy)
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
