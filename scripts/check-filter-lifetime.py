from collections import Counter
from pathlib import Path
from tempfile import TemporaryDirectory

from project_edits import scan_groups
from rule_controls import Finding, check, driver, edits, package, primary_ranges, require


CASES = {
    "single_char_lifetime_names": """#![warn(clippy::single_char_lifetime_names)]
struct Pair<'a, 'name>(&'a str, &'name str);
impl<'b, 'second> Pair<'b, 'second> {
    fn get(&self) -> &'b str { self.0 }
}
fn first<'x>(v: &'x str, _: &'_ str) -> &'x str { v }
fn main() { 'a: { break 'a; } }
""",
    "iter_filter": """#![warn(clippy::iter_filter_is_some, clippy::iter_filter_is_ok)]
struct Custom;
impl Custom { fn filter(self, _: fn(&Option<u8>) -> bool) {} }
fn main() {
    let a = [Some(1), None];
    let b = [Ok(1), Err(2)];
    let _ = a.into_iter().filter(Option::is_some);
    let _ = a.into_iter().filter(|x| x.is_some());
    let _ = b.into_iter().filter(Result::is_ok);
    let _ = b.into_iter().filter(|&x| { x.is_ok() });
    let _ = a.into_iter().filter(|x| { println!("side"); x.is_some() });
    let _ = a.into_iter().filter(/* keep */ Option::is_some);
    let _ = b.into_iter().filter(Result::is_ok).map(|x| x);
    let _ = b.iter().filter(|x| x.is_ok());
    Custom.filter(Option::is_some);
    let outer = Some(1);
    let _ = a.into_iter().filter(|_| outer.is_some());
    let _ = a.into_iter().filter(|x| lookalike::Option::is_some(x));
}
mod lookalike {
    pub struct Option;
    impl Option {
        pub fn is_some(_: &std::option::Option<i32>) -> bool { true }
    }
}
""",
}


def names(case):
    if case == "iter_filter":
        return {"clippy::iter_filter_is_some", "clippy::iter_filter_is_ok"}
    return {"clippy::" + case}


def compare(directory, root, case, source, lines):
    selected = names(case)
    ranges, suggestions = Counter(), Counter()
    expected = driver(directory, source, selected, primary_ranges=ranges, suggestions=suggestions)
    require("reference lines", Counter(lines), Counter(site.line for site, _ in expected.elements()))
    require("reference suggestion count", len(lines) if case == "iter_filter" else 0, suggestions.total())
    report = check(root, source, selected, expected, messages=True, clippy=True)
    require("full primary spans", ranges, primary_ranges(report, selected))
    actual = Counter(
        (Finding(row["code"], row["path"], row["line"], row["column"], row["severity"]), group)
        for row in report["diagnostics"] if row["code"] in selected
        for group in scan_groups(row, lambda path: path)
    )
    require("exact edits and applicability", suggestions, actual)
    return report


def main():
    for case, source in CASES.items():
        with TemporaryDirectory(dir="scratch") as directory:
            folder = Path(directory).resolve()
            root = package(folder)
            if case == "iter_filter":
                lines = [7, 8, 9, 10]
                changed = source.replace("a.into_iter().filter(Option::is_some)", "a.into_iter().flatten()")
                changed = changed.replace("b.into_iter().filter(|&x| { x.is_ok() })", "b.into_iter().flatten()")
                remaining = [8, 9]
            else:
                lines = [2, 3, 6]
                changed = source.replace("'x", "'input")
                remaining = [2, 3]
            original = compare(folder, root, case, source, lines)
            revised = compare(folder, root, case, changed, remaining)
            edits(root, (source, original), (changed, revised), clippy=True)


if __name__ == "__main__":
    main()
