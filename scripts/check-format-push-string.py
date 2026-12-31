"""Compare full primary spans and served edits on the original breadth controls."""
from collections import Counter
import json
from pathlib import Path
import subprocess
from tempfile import TemporaryDirectory

from rule_controls import check, driver, edits, package, require

LINT = "clippy::format_push_string"
SOURCE = '''#![allow(dead_code)]
#![warn(clippy::format_push_string)]

fn direct(out: &mut String, value: usize) {
    out.push_str(&format!("{value}"));
}
fn append(mut out: String, value: usize) -> String {
    out += &format!("{value}");
    out.push_str(&(format!("{value}")));
    let saved = format!("{value}");
    out.push_str(&saved);
    out
}
struct Custom;
impl Custom {
    fn push_str(&mut self, _: &str) {}
}
fn custom(out: &mut Custom, value: usize) {
    out.push_str(&format!("{value}"));
}
fn shadowed(out: &mut String, value: usize) {
    macro_rules! format {
        ($value:expr) => { $value.to_string() };
    }
    out.push_str(&format!(value));
}

fn main() {}
'''
SPANS = [(5, 5, 5, 38), (8, 5, 8, 31), (9, 5, 9, 40)]
BEFORE = 'out.push_str(&format!("{value}"));'
AFTER = 'let saved = format!("{value}"); out.push_str(&saved);'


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
