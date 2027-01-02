"""Compare early never statements in manual_let_else with pinned Clippy."""
LINT = "clippy::manual_let_else"
SOURCE = r'''#![allow(unused, unreachable_code, clippy::never_loop)]
#![warn(clippy::manual_let_else)]
fn g() -> Option<()> { None }
fn main() {}
fn fire() {
    let first = if let Some(item) = g() { item } else { panic!(); () };
    let buried = if let Some(item) = g() { item } else { panic!(); if true { () } else { panic!() } };
    let loop_break = if let Some(item) = g() { item } else { loop { panic!(); break (); } };
    let labeled = if let Some(item) = g() { item } else { 'a: loop { panic!(); loop { break 'a (); } } };
    let conditional = if let Some(item) = g() { item } else { if true { panic!(); }; () };
    let deferred = if let Some(item) = g() { item } else { let _ = || panic!(); () };
    let break_first = if let Some(item) = g() { item } else { loop { break (); panic!(); } };
    #[allow(clippy::manual_let_else)]
    let suppressed = if let Some(item) = g() { item } else { panic!(); () };
}
fn diverge() -> ! { unreachable!() }
fn direct_call(value: Option<u32>) {
    let direct = if let Some(item) = value { item } else { ordinary(); diverge(); 4 };
}
fn ordinary() {}
fn returning(value: Option<()>) { let v = if let Some(n) = value { n } else { ordinary(); () }; }
macro_rules! panic { () => {{ () }} }
fn shadowed(value: Option<()>) {
    let not_never = if let Some(item) = value { item } else { panic!(); () };
}
'''


if __name__ == "__main__":
    from collections import Counter
    from pathlib import Path
    from tempfile import TemporaryDirectory
    from rule_controls import Finding, check, driver, edits, locations, package, require

    with TemporaryDirectory(dir="scratch") as tmp:
        folder = Path(tmp).resolve()
        root = package(folder)
        reports = []
        for text, lines in [(SOURCE, (6, 7, 8, 9, 18)), (SOURCE.replace("warn(", "allow("), ())]:
            fixes = Counter()
            ranges = Counter()
            expected = driver(folder, text, {LINT}, suggestions=fixes, ordered_ranges=ranges)
            require("primary lines", Counter(lines), Counter(site.line for site in locations(expected).elements()))
            print("Pinned suggestion groups", fixes.total(), flush=True)
            report = check(root, text, {LINT}, expected, messages=True, clippy=True)
            observed = Counter()
            for row in report["diagnostics"]:
                if row["code"] != LINT:
                    continue
                assert not row.get("suggestions"), row
                site = Finding(LINT, row["path"], row["line"], row["column"], row["severity"])
                observed[site, tuple(
                    (span["path"], span["line"], span["column"], span["end_line"], span["end_column"])
                    for span in row["primary_spans"]
                )] += 1
            require("ordered primary spans", ranges, observed)
            reports.append((text, report))
        edits(root, *reports, clippy=True)
