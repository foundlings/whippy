"""Compare discarded Result matches and labelled exits with pinned Clippy."""
LINT = "clippy::manual_let_else"
SOURCE = """#![allow(dead_code, unused_labels, unreachable_code)]
#![warn(clippy::manual_let_else)]
fn discard(input: Result<i32, ()>) {
    _ = match input { Ok(x) => x, Err(_) => unsafe { core::hint::unreachable_unchecked(); } };
    _ = match input { Ok(x) => x, Err(_) => 'label: { panic!(); } };
    _ = match input { Ok(x) => x, Err(_) => 'label: { break 'label 0; panic!(); } };
    _ = match input { Ok(x) => x, Err(_) => { 0 } };
    _ = match input { Ok(x) if x > 0 => x, _ => panic!() };
    _ = match input { Ok(x) => x + 1, Err(_) => panic!() };
}
fn unit(input: Result<(), ()>) {
    _ = match input { Ok(()) => (), Err(_) => panic!() };
}
mod custom {
    enum Other { Ok(i32), Err(()) }
    use Other::*;
    fn shadow(input: Other) {
        _ = match input { Ok(x) => x, Err(_) => panic!() };
    }
}
fn main() {}
"""
if __name__ == "__main__":
    from collections import Counter
    from pathlib import Path
    from tempfile import TemporaryDirectory
    from rule_controls import Finding, check, driver, edits, locations, package, require

    with TemporaryDirectory(dir="scratch") as tmp:
        folder = Path(tmp).resolve()
        root = package(folder)
        reports = []
        for text, lines in [(SOURCE, (4, 5)), (SOURCE.replace("warn(", "allow("), ())]:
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
