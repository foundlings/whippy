"""Check negatable standard predicates and written De Morgan conditions."""
from collections import Counter
from pathlib import Path
import tempfile

from rule_controls import Finding, check, driver, edits, locations, package, require


LINT = "clippy::nonminimal_bool"
SOURCE = r'''#![allow(unused, clippy::all)]
#![warn(clippy::nonminimal_bool)]
type Maybe<T> = Option<T>;
struct Custom;
impl Custom {
    fn is_some(self) -> bool { false }
    fn is_ok(self) -> bool { false }
    fn is_some_and(self, f: impl FnOnce(i32) -> bool) -> bool { f(2) }
}
fn read() -> Result<Option<i32>, ()> { Ok(Some(1)) }
fn checks(x: Maybe<i32>, r: Result<i32, ()>, f: Option<f32>, b: Option<bool>,
          nested: Option<Result<(), ()>>, a: bool, c: bool) -> Result<(), ()> {
    let _ = !x.is_some();
    let _ = !x.is_none();
    let _ = !r.is_ok();
    let _ = !r.is_err();
    let _ = !x.is_some_and(|value| value >= 5);
    let _ = !x.is_none_or(|value| value != 4);
    let _ = !b.is_some_and(|value| !value);
    let _ = !nested.is_none_or(|value| value.is_ok());
    let _ = a && !read()?.is_none();
    assert!(!read()?.is_some());
    assert!(!r.is_err(),);
    let _ = !a && !next(c) && !(next(c) && next(a));
    let _ = c || (!a && !c && !next(a) && !(next(c) && next(false)));
    let _ = !a && !c;
    let _ = !a && !c && (next(c) && next(a));
    let _ = !Custom.is_some();
    let _ = !Custom.is_ok();
    let _ = !Custom.is_some_and(|value| value == 2);
    let _ = !b.is_none_or(|value| value);
    let _ = !f.is_some_and(|value| value > 3.0);
    let _ = !x.is_some_and(|value| { value > 3 });
    let _ = !(&x).is_some();
    assert!(!Custom.is_some());
    assert!(!a && x.is_some());
    Ok(())
}
fn next(v: bool) -> bool { v }
#[clippy::msrv = "1.81"]
fn old(x: Option<u8>) { let _ = !x.is_some_and(|v| v == 4); }
#[clippy::msrv = "1.82"]
#[deny(clippy::nonminimal_bool)]
fn new(x: Option<u8>) { let _ = !x.is_some_and(|v| v == 4); }
#[allow(clippy::nonminimal_bool)]
fn quiet(x: Option<u8>) { let _ = !x.is_none(); }
fn shadow(x: Option<u8>) {
    macro_rules! assert { ($e:expr) => { () } }
    assert!(!x.is_none());
}
fn trivia() -> Result<(), ()> {
    assert!(
        !read()?
        .is_some()
    );
    assert!( !read()?.is_none() );
    assert!(/* keep position */ !read()?.is_some() );
    assert!( !Custom.is_ok() );
    assert!(!read()?.is_some());
    Ok(())
}
fn main() {}
'''


def edit(text):
    return (text.replace("!x.is_some();", "x.is_none();", 1)
            .replace("assert!(!read()?.is_some());", "assert!(read()?.is_none());", 1)
            .replace("!a && !next(c) && !(next(c) && next(a))", "!(a || next(c) || next(c) && next(a))")
            .replace('msrv = "1.82"', 'msrv = "1.81"'))


def verify(directory):
    root = package(directory)
    before = driver(directory, SOURCE, [LINT])
    changed = edit(SOURCE)
    after = driver(directory, changed, [LINT])
    expected = Counter(Finding(LINT, "main.rs", line, 18 if line in (21, 25) else 13, "warning")
                       for line in range(13, 26))
    expected[Finding(LINT, "main.rs", 44, 33, "error")] += 1
    expected.update(Finding(LINT, "main.rs", line, column, "warning")
                    for line, column in ((53, 9), (56, 14), (57, 33), (59, 13)))
    require("original predicate and order guards", expected, locations(before))
    require("edited predicates and minimum version",
            Counter(site for site in expected if site.line not in (13, 22, 24, 44)), locations(after))
    original_report = check(root, SOURCE, [LINT], before, messages=True)
    edited_report = check(root, changed, [LINT], after, messages=True)
    edits(root, (SOURCE, original_report), (changed, edited_report))
    check(root, SOURCE, [LINT], before, clippy=True)
    (directory / "clippy.toml").write_text('msrv = "1.81"\n')
    (root / "clippy.toml").write_text('msrv = "1.81"\n')
    configured = driver(directory, SOURCE, [LINT])
    require("local overrides and configured minimum",
            Counter(site for site in expected if site.line not in (17, 18, 19, 20)),
            locations(configured))
    check(root, SOURCE, [LINT], configured)
    print(f"Boolean predicates matched {before.total()} original and {after.total()} edited sites with reversal and MSRV guards.")


with tempfile.TemporaryDirectory(dir="scratch") as directory:
    verify(Path(directory).resolve())
