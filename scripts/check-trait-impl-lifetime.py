"""Compare borrowed trait impl lifetime spans and edit groups with Clippy."""
from collections import Counter
import json
from pathlib import Path
import subprocess
from tempfile import TemporaryDirectory

from nagz_differential import Finding
from project_edits import cargo_groups, scan_groups
from rule_controls import check, edits, package, require

LINT = "clippy::needless_lifetimes"
SOURCE = """#![warn(clippy::needless_lifetimes)]
#![allow(dead_code)]

trait Eligible {}
impl<'entry, T> Eligible for &'entry T where T: Sync {}

trait Coupled<'out> {}
impl<'entry, T> Coupled<'entry> for &'entry T {}

trait Bounded {}
impl<'entry, T> Bounded for &'entry T where T: 'entry {}

trait InBody { fn retain(&self); }
impl<'entry> InBody for &'entry u8 {
    fn retain(&self) {
        let _: &'entry u8 = self;
    }
}

fn main() {}

trait OnlyLifetime {}
impl<'only> OnlyLifetime for &'only i64 {}

trait WithConst {}
impl<'entry, const N: usize> WithConst for &'entry [u8; N] {}
"""
POSITIVES = (5, 23, 26)


def pinned(folder, source, level, positives):
    source_file = folder / "main.rs"
    source_file.write_text(source)
    run = subprocess.run(
        ["clippy-driver", "--edition=2024", "--emit=metadata", "--error-format=json",
         "--out-dir", folder, source_file], capture_output=True, text=True, timeout=120,
    )
    severity = "error" if level == "deny" else "warning"
    assert run.returncode == int(bool(positives) and level == "deny")
    messages, ranges, suggestions = Counter(), {}, Counter()
    for row in map(json.loads, run.stderr.splitlines()):
        if (row.get("code") or {}).get("code") != LINT:
            if row["level"] == "error" and not row["message"].startswith("aborting due to "):
                raise ValueError(row["message"])
            continue
        primary = tuple((s["line_start"], s["column_start"], s["line_end"], s["column_end"])
                        for s in row["spans"] if s["is_primary"])
        assert len(primary) == 2 and row["level"] == severity
        line, column = primary[0][:2]
        site = Finding(LINT, "main.rs", line, column, severity)
        messages[site, row["message"]] += 1
        ranges[site] = primary
        group, = cargo_groups(row, lambda _: "main.rs")
        assert len(group) == 2 and all(part[-2:] == ("", "MachineApplicable") for part in group)
        suggestions[site, group] += 1
    require("pinned impl sites", Counter({Finding(LINT, "main.rs", at, 6, severity): 1
                                          for at in positives}),
            Counter(site for site, _ in messages.elements()))
    return messages, ranges, suggestions


def scanned(root, source, oracle, clippy):
    messages, expected_ranges, expected_suggestions = oracle
    report = check(root, source, {LINT}, messages, messages=True, clippy=clippy)
    ranges = {}
    suggestions = Counter()
    for row in report["diagnostics"]:
        if row["code"] != LINT:
            continue
        site = Finding(LINT, row["path"], row["line"], row["column"], row["severity"])
        ranges[site] = tuple((s["line"], s["column"], s["end_line"], s["end_column"])
                             for s in row.get("primary_spans", []))
        suggestions.update((site, group) for group in scan_groups(row, lambda name: name))
    require("ordered impl spans", expected_ranges, ranges)
    require("grouped impl deletions", expected_suggestions, suggestions)
    return report


def main():
    with TemporaryDirectory() as temporary:
        folder = Path(temporary).resolve()
        root = package(folder)
        for level in ("warn", "deny", "allow"):
            source = SOURCE.replace("#![warn(", f"#![{level}(")
            oracle = pinned(folder, source, level, () if level == "allow" else POSITIVES)
            for clippy in (False, True):
                scanned(root, source, oracle, clippy)
        original = pinned(folder, SOURCE, "warn", POSITIVES)
        changed = SOURCE.replace("impl<'entry, T> Eligible for &'entry T", "impl<T> Eligible for &T")
        changed = changed.replace("impl<'only> OnlyLifetime for &'only i64", "impl OnlyLifetime for &i64")
        changed = changed.replace("impl<'entry, const N: usize> WithConst for &'entry [u8; N]",
                                  "impl<const N: usize> WithConst for &[u8; N]")
        edited = pinned(folder, changed, "warn", ())
        for clippy in (False, True):
            initial = scanned(root, SOURCE, original, clippy)
            final = scanned(root, changed, edited, clippy)
            edits(root, (SOURCE, initial), (changed, final), clippy=clippy)
    print("Borrowed trait impl spans, paired deletions and served reversals matched")


if __name__ == "__main__":
    main()
