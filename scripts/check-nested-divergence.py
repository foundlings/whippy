"""Check manual_let_else against pinned Clippy and served reversals."""
LINT = "clippy::manual_let_else"
SOURCE = """#![deny(clippy::manual_let_else)]
fn unpack(value: Option<u32>, b: bool) {
    let x = if let Some(n) = value { n } else { if b { return } else { panic!() } };
    let y = if let Some(n) = value { n } else { if panic!() {}; };
    let z = if let Some(n) = value { n } else { match panic!() { _ => {} }; };
    let t = if let Some(n) = value { n } else if b { return } else { panic!() };
    let u = if let Some(n) = value { n } else { match b { true => return, false => panic!() } };
    let a = if let Some(n) = value { n } else { if b { return } else { 3 } };
    let c = if let Some(n) = value { n } else { let _ = || panic!(); 4 };
}
fn main() {}
"""


if __name__ == "__main__":
    from collections import Counter
    from pathlib import Path
    from tempfile import TemporaryDirectory
    from rule_controls import check, driver, edits, package, require

    with TemporaryDirectory(dir="scratch") as tmp:
        folder = Path(tmp).resolve()
        root = package(folder)
        reports = []
        for text, lines in [(SOURCE, range(3, 8)), (SOURCE.replace("deny(", "allow("), ())]:
            fixes = Counter()
            expected = driver(folder, text, {LINT}, suggestions=fixes)
            require("nested divergent branches", Counter(lines),
                    Counter(site.line for site, _ in expected.elements()))
            report = check(root, text, {LINT}, expected, messages=True, clippy=True)
            print("Pinned suggestions", fixes.total(), "Whippy suggestion sites",
                  sum(bool(row.get("suggestions")) for row in report["diagnostics"] if row["code"] == LINT))
            reports.append((text, report))
        edits(root, *reports, clippy=True)
