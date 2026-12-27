"""Compare out-of-bounds indexing primary sites and source levels with Clippy."""
from collections import Counter
import json
import os
from pathlib import Path
import subprocess
import sys
import tempfile


ROOT = Path(__file__).resolve().parents[1]
LINT = "clippy::out_of_bounds_indexing"


def source_without_aux_macro(path):
    text = path.read_text()
    if text.count("extern crate proc_macros;") != 1:
        raise ValueError(f"expected one proc macro import in {path}")
    if text.count("use proc_macros::with_span;") != 1:
        raise ValueError(f"expected one proc macro use in {path}")
    text = text.replace("extern crate proc_macros;",
                        "macro_rules! with_span { ($($tokens:tt)*) => {}; }")
    return text.replace("use proc_macros::with_span;", "                                  ")


def clippy(path, text, folder):
    control = folder / path.name
    control.write_text(text)
    command = ["clippy-driver", "--edition=2024", "--emit=metadata",
               "--check-cfg=cfg()", "--error-format=json", "--out-dir", str(folder)]
    run = subprocess.run(command + [str(control)],
                         env=dict(os.environ, CLIPPY_CONF_DIR=str(path.parent.resolve())),
                         stdout=subprocess.PIPE, stderr=subprocess.PIPE,
                         text=True, check=False)
    sites = Counter()
    levels = Counter()
    for line in run.stderr.splitlines():
        item = json.loads(line)
        code = item.get("code") or {}
        if code.get("code") != LINT:
            continue
        primary = [span for span in item["spans"] if span["is_primary"]]
        if len(primary) != 1:
            raise ValueError(f"expected one primary span: {item}")
        span = primary[0]
        site = (path.name, span["line_start"], span["column_start"])
        sites[site] += 1
        levels[site, item["level"]] += 1
    if run.returncode not in (0, 1):
        raise ValueError(f"Clippy control failed ({run.returncode}): {run.stderr[-1000:]}")
    return sites, levels


def whippy(path, text, folder):
    package = folder / f"package-{path.stem}"
    (package / "src").mkdir(parents=True)
    (package / "src" / "main.rs").write_text(text)
    (package / "Cargo.toml").write_text(
        '[workspace]\n[package]\nname="bounds_control"\nversion="0.1.0"\n'
        'edition="2024"\n[[bin]]\nname="bounds_control"\npath="src/main.rs"\n'
        'test=false\n')
    subprocess.run(["cargo", "generate-lockfile", "--offline", "--quiet"],
                   cwd=package, check=True)
    binary = Path(os.environ.get("WHIPPY", "target/release/whippy"))
    if not binary.is_absolute():
        binary = ROOT / binary
    run = subprocess.run([str(binary), str(package), "--message-format=json"],
                         cwd=ROOT, stdout=subprocess.PIPE, stderr=subprocess.PIPE,
                         text=True, check=False)
    try:
        report = json.loads(run.stdout)
    except json.JSONDecodeError as error:
        raise ValueError(f"Whippy returned invalid JSON: {run.stderr[-1000:]}") from error
    expected_status = {"clean": 0, "findings": 1, "incomplete": 3}
    if run.returncode != expected_status.get(report.get("outcome")):
        raise ValueError(f"Whippy exit mismatch: {run.returncode} {report.get('outcome')}")
    sites = Counter()
    for diagnostic in report["diagnostics"]:
        if diagnostic["code"] != LINT:
            continue
        line, column = diagnostic.get("line"), diagnostic.get("column")
        if type(line) is not int or type(column) is not int:
            raise ValueError(f"bounds diagnostic has no primary position: {diagnostic}")
        sites[path.name, line, column] += 1
    return report, sites


def compare(name, expected, actual):
    missed = expected - actual
    extra = actual - expected
    print(name, "matched", (expected & actual).total(), "missed", missed.total(),
          "extra", extra.total())
    if missed or extra:
        raise ValueError({"control": name, "missed": missed, "extra": extra})


def severity(path, report):
    return Counter(((path.name, d["line"], d["column"]), d.get("severity"))
                   for d in report["diagnostics"] if d["code"] == LINT)


def main():
    scratch = ROOT / "scratch"
    scratch.mkdir(exist_ok=True)
    cases = [
        ("index", Counter({("indexing_slicing_index.rs", 45, 5): 1,
                           ("indexing_slicing_index.rs", 48, 5): 1,
                           ("indexing_slicing_index.rs", 70, 5): 1,
                           ("indexing_slicing_index.rs", 86, 5): 1,
                           ("indexing_slicing_index.rs", 96, 13): 1})),
        ("slice", Counter({("indexing_slicing_slice.rs", 117, 8): 1,
                           ("indexing_slicing_slice.rs", 130, 12): 1,
                           ("indexing_slicing_slice.rs", 132, 11): 1,
                           ("indexing_slicing_slice.rs", 140, 8): 1})),
    ]
    with tempfile.TemporaryDirectory(prefix="bounds.", dir=scratch) as directory:
        folder = Path(directory)
        for name, pinned in cases:
            path = ROOT / "corpus" / "clippy" / "ui" / f"indexing_slicing_{name}.rs"
            text = source_without_aux_macro(path)
            expected, levels = clippy(path, text, folder)
            compare(f"pinned {name} Clippy sites", pinned, expected)
            if any(level != "error" for (_, level) in levels):
                raise ValueError(f"pinned {name} sites were not denied: {levels}")
            report, actual = whippy(path, text, folder)
            compare(f"pinned {name}", expected, actual)
            compare(f"pinned {name} severity", levels, severity(path, report))
            print("  outcome", report["outcome"], "Clippy levels", levels)

        level_path = ROOT / "corpus" / "typed" / "out_of_bounds_levels.rs"
        level_text = '''#![allow(clippy::indexing_slicing)]
fn default_level() { let values = [0; 2]; values[2]; }
#[warn(clippy::out_of_bounds_indexing)]
fn warning_level() { let values = [0; 2]; values[2]; }
#[deny(clippy::out_of_bounds_indexing)]
fn deny_level() { let values = [0; 2]; values[2]; }
#[allow(clippy::out_of_bounds_indexing)]
fn allow_level() { let values = [0; 2]; values[2]; }
#[forbid(clippy::out_of_bounds_indexing)]
fn forbidden() { let values = [0; 2]; values[2]; }
#[allow(clippy::correctness)]
fn correctness() { let values = [0; 2]; values[2]; }
#[allow(clippy::restriction)]
fn restriction() { let values = [0; 2]; values[2]; }
struct Custom;
impl std::ops::Index<usize> for Custom {
    type Output = u8;
    fn index(&self, _: usize) -> &u8 { &0 }
}
fn valid(runtime: usize, slice: &[u8], vector: Vec<u8>) {
    let values = &[0u8; 2];
    let _ = (&values[2..], &values[..2], &values[..=1]);
    let _ = (values[runtime], slice[9], vector[9], Custom[9]);
}
fn main() {}
'''
        expected, levels = clippy(level_path, level_text, folder)
        if Counter(level for (_, level), count in levels.items() for _ in range(count)) != Counter(
                {"error": 4, "warning": 1}):
            raise ValueError(f"unexpected Clippy level control: {levels}")
        report, actual = whippy(level_path, level_text, folder)
        compare("default, warn, deny and allow", expected, actual)
        compare("effective severity", levels, severity(level_path, report))
        if any(diagnostic["code"] == "clippy::indexing_slicing"
               for diagnostic in report["diagnostics"]):
            raise ValueError("indexing_slicing allow did not remain independent")
        print("  Clippy levels", levels, "indexing_slicing stayed allowed")


if __name__ == "__main__":
    try:
        main()
    except (OSError, ValueError, subprocess.CalledProcessError) as error:
        print(f"bounds check failed: {error}", file=sys.stderr)
        raise SystemExit(1) from error
