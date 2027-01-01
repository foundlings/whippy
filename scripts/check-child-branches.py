"""Compare incomplete standard Child waits with pinned Clippy and served edits."""
from collections import Counter
from pathlib import Path
from tempfile import TemporaryDirectory

from nagz_differential import Finding
from project_edits import scan_groups
from rule_controls import check, driver, edits, package, primary_ranges, require

LINT = "clippy::zombie_processes"
MESSAGE = "spawned process is not `wait()`ed on in all code paths"
SPAWN = 'std::process::Command::new("never-run").spawn().unwrap()'

SOURCE = f'''#![warn(clippy::zombie_processes)]
use std::process::Child;

fn early(flag: bool) {{ let mut child = {SPAWN}; if flag {{ return; }} child.wait().unwrap(); }}
fn no_else(flag: bool) {{ let mut child = {SPAWN}; if flag {{ child.wait().unwrap(); }} }}
fn then_only(flag: bool) {{ let mut child = {SPAWN}; if flag {{ child.wait().unwrap(); }} else {{ }} }}
fn else_only(flag: bool) {{ let mut child = {SPAWN}; if flag {{ }} else {{ child.wait().unwrap(); }} }}
fn both(flag: bool) {{ let mut child = {SPAWN}; if flag {{ child.wait().unwrap(); }} else {{ child.wait().unwrap(); }} }}
fn following_wait(flag: bool) {{ let mut child = {SPAWN}; if flag {{ child.kill().unwrap(); }} child.wait().unwrap(); }}
fn wait_or_transfer(flag: bool) {{ let mut child = {SPAWN}; if flag {{ child.wait().unwrap(); }} else {{ consume(child); }} }}
fn transferred() {{ let child = {SPAWN}; consume(child); }}
fn custom_method() {{ let mut child = {SPAWN}; child.custom_wait(); }}
fn returning_wait() -> std::io::Result<std::process::ExitStatus> {{ let mut child = {SPAWN}; return child.wait(); }}
trait ChildExtension {{ fn custom_wait(&mut self); }}
impl ChildExtension for Child {{ fn custom_wait(&mut self) {{}} }}
fn return_child() -> Child {{ return {SPAWN}; }}
fn transfer_child() {{ consume({SPAWN}); }}
fn consume(_: Child) {{}}
fn main() {{}}
'''


def expected_for(source, case_names):
    expected = Counter()
    for line_number, line in enumerate(source.splitlines(), 1):
        if any(line.startswith(f"fn {name}(") for name in case_names):
            start = line.index(SPAWN)
            site = Finding(LINT, "main.rs", line_number, start + 1, "warning")
            expected[(site, MESSAGE)] += 1
    return expected


def ranges_for(source, case_names):
    expected = Counter()
    for line_number, line in enumerate(source.splitlines(), 1):
        if any(line.startswith(f"fn {name}(") for name in case_names):
            start = line.index(SPAWN)
            end = start + len(SPAWN)
            site = Finding(LINT, "main.rs", line_number, start + 1, "warning")
            expected[(site, line_number, end + 1)] += 1
    return expected


def run_case(folder, root, source, case_names):
    expected = expected_for(source, case_names)
    suggestions = Counter()
    pinned_ranges = Counter()
    observed = driver(folder, source, {LINT}, suggestions=suggestions,
                      primary_ranges=pinned_ranges)
    require("pinned warning sites and exact messages", expected, observed)
    require("pinned primary ranges", ranges_for(source, case_names), pinned_ranges)
    require("no machine-applicable suggestions", Counter(), suggestions)
    for compat in (False, True):
        report = check(root, source, {LINT}, expected, messages=True, clippy=compat)
        require("no Whippy edits", Counter(), Counter(
            group for row in report["diagnostics"] if row["code"] == LINT
            for group in scan_groups(row, lambda path: path)))
        observed_ranges = primary_ranges(report, {LINT})
        require("Whippy primary ranges", pinned_ranges, observed_ranges)
    return expected


def main():
    with TemporaryDirectory(dir="scratch") as temporary:
        folder = Path(temporary).resolve()
        root = package(folder)
        positive = ("early", "no_else", "then_only", "else_only")
        before = run_case(folder, root, SOURCE, positive)

        repaired = SOURCE.replace(
            "fn early(flag: bool) { let mut child = " + SPAWN
            + "; if flag { return; } child.wait().unwrap(); }",
            "fn early(flag: bool) { let mut child = " + SPAWN
            + "; if flag { child.wait().unwrap(); return; } child.wait().unwrap(); }",
        ).replace(
            "fn no_else(flag: bool) { let mut child = " + SPAWN
            + "; if flag { child.wait().unwrap(); } }",
            "fn no_else(flag: bool) { let mut child = " + SPAWN
            + "; if flag { child.wait().unwrap(); } else { child.wait().unwrap(); } }",
        ).replace(
            "fn then_only(flag: bool) { let mut child = " + SPAWN
            + "; if flag { child.wait().unwrap(); } else { } }",
            "fn then_only(flag: bool) { let mut child = " + SPAWN
            + "; if flag { child.wait().unwrap(); } else { child.wait().unwrap(); } }",
        ).replace(
            "fn else_only(flag: bool) { let mut child = " + SPAWN
            + "; if flag { } else { child.wait().unwrap(); } }",
            "fn else_only(flag: bool) { let mut child = " + SPAWN
            + "; if flag { child.wait().unwrap(); } else { child.wait().unwrap(); } }",
        )
        if repaired == SOURCE:
            raise ValueError("served repair controls did not change the source")
        after = run_case(folder, root, repaired, ())
        for compat in (False, True):
            edits(root, (SOURCE, check(root, SOURCE, {LINT}, before, clippy=compat)),
                  (repaired, check(root, repaired, {LINT}, after, clippy=compat)), clippy=compat)
    print("Branch warnings, exact messages and ranges, and served reversals matched")


if __name__ == "__main__":
    main()
