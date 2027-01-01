"""Compare bounded Result aliases and explicit Ok closures with pinned Clippy."""
from collections import Counter
from pathlib import Path
from tempfile import TemporaryDirectory

from project_edits import scan_groups
from rule_controls import Finding, check, driver, edits, locations, package, primary_ranges, require

LINT = "clippy::result_large_err"
NAMES = {LINT, "unfulfilled_lint_expectations"}
SOURCE = '''#![warn(clippy::result_large_err)]
type Large128 = [u8; 128];
type Large127 = [u8; 127];
type Large256 = [u8; 256];
type Fallible128<T> = Result<T, Large128>;
type Fallible127<T> = Result<T, Large127>;
type Fallible256<T> = Result<T, Large256>;
enum LocalResult<T, E> { Ok(T), Err(E) }
mod custom { pub fn Ok<T, E>(value: T) -> super::LocalResult<T, E> { super::LocalResult::Ok(value) } }
fn alias_128() -> Fallible128<()> { Ok(()) } // lint: threshold boundary
fn alias_256() -> Fallible256<()> { Ok(()) } // lint
fn direct_256() -> Result<(), Large256> { Ok(()) } // lint: existing direct control
fn small_127() -> Result<(), [u8; 127]> { Ok(()) } // quiet: below threshold
fn custom_result() -> LocalResult<(), Large256> { custom::Ok(()) } // quiet: custom Result
fn closures() {
    let closure_128 = || Ok::<(), Large128>(()); // lint: threshold boundary
    let closure_256 = || Ok::<(), Large256>(()); // lint
    let custom_ok = || custom::Ok::<(), Large256>(()); // quiet: custom Ok
    let _ = (closure_128, closure_256, custom_ok);
}
fn main() {}
'''


def no_edits(report):
    require("no Whippy edits", Counter(), Counter(
        group for row in report["diagnostics"] if row["code"] == LINT
        for group in scan_groups(row, lambda path: path)))


def main():
    for level in ("warning", "error"):
        source = SOURCE.replace("#![warn(", "#![deny(" if level == "error" else "#![warn(", 1)
        expected = Counter()
        ranges = Counter()
        for number, line in enumerate(source.splitlines(), 1):
            if "// lint" not in line:
                continue
            closure = "closure_" in line
            column = line.index("||") + 1 if closure else line.index("Fallible" if "alias_" in line else "Result") + 1
            if closure:
                end_column = line.index("; //") + 1
            elif "alias_" in line:
                end_column = line.index(" {", line.index("Fallible")) + 1
            else:
                end_column = line.index(" {") + 1
            finding = Finding(LINT, "main.rs", number, column, level)
            message = "the `Err`-variant returned from this closure is very large" if closure else "the `Err`-variant returned from this function is very large"
            expected[finding, message] += 1
            ranges[finding, number, end_column] += 1
        with TemporaryDirectory(dir="scratch") as temporary:
            folder = Path(temporary).resolve()
            driver_folder = folder / "driver"
            driver_folder.mkdir()
            root = package(folder)
            observed_ranges = Counter()
            suggestions = Counter()
            pinned = driver(driver_folder, source, NAMES, primary_ranges=observed_ranges, suggestions=suggestions)
            require("no driver edits", Counter(), suggestions)
            require(f"{level} pinned locations and messages", expected, pinned)
            require(f"{level} pinned primary spans", ranges, observed_ranges)
            report = check(root, source, NAMES, pinned, messages=True, clippy=True)
            no_edits(report)
            require(f"{level} Whippy primary spans", ranges, primary_ranges(report, NAMES))

            repaired = source.replace("Fallible256<()> { Ok(()) } // lint", "Fallible127<()> { Ok(()) } // quiet", 1)
            repaired = repaired.replace("|| Ok::<(), Large256>(()); // lint", "|| Ok::<(), Large127>(()); // quiet", 1)
            repaired_pinned_ranges = Counter()
            repaired_pinned = driver(driver_folder, repaired, NAMES, primary_ranges=repaired_pinned_ranges)
            removed_lines = {
                number for number, line in enumerate(source.splitlines(), 1)
                if "alias_256" in line or "closure_256" in line
            }
            repaired_expected = Counter({
                key: count for key, count in expected.items() if key[0].line not in removed_lines
            })
            repaired_ranges = Counter({
                key: count for key, count in ranges.items() if key[0].line not in removed_lines
            })
            require(f"{level} repaired pinned findings", repaired_expected, repaired_pinned)
            require(f"{level} repaired pinned spans", repaired_ranges, repaired_pinned_ranges)
            repaired_report = check(root, repaired, NAMES, repaired_pinned, messages=True, clippy=True)
            no_edits(repaired_report)
            require(f"{level} repaired Whippy spans", repaired_ranges, primary_ranges(repaired_report, NAMES))
            edits(root, (source, report), (repaired, repaired_report), (source, report), clippy=True)


if __name__ == "__main__":
    main()
