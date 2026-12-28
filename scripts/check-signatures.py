"""Check written signature diagnostics and served edit replay against original controls."""
from collections import Counter
from pathlib import Path
from tempfile import TemporaryDirectory

from rule_controls import check, driver, edits, locations, package

SOURCE = """#![allow(dead_code, unused_variables, clippy::needless_lifetimes)]
#![warn(clippy::type_repetition_in_bounds)]
struct Widget;
impl Widget {
    fn consume(self: Self) {}
    fn borrow<'a>(self: &'a Self) {}
    #[deny(clippy::needless_arbitrary_self_type)]
    fn change(self: &mut Self) {}
    fn normal(&self) {}
    fn nested(self: Box<Self>) {}
    fn rebind(mut self: &mut Self) {}
    #[allow(clippy::needless_arbitrary_self_type)]
    fn hidden(self: Self) {}
}

fn split<T: Copy>() where T: Send {}
fn split_lifetime<'a, 'b: 'a, 'c>() where 'b: 'c {}
fn distinct<T: Copy, U>() where U: Send {}
#[allow(clippy::multiple_bound_locations)]
fn suppressed_split<T: Copy>() where T: Send {}

fn omitted<'unused>(_: &str) {}
fn kept<'used>(_: &'used str) {}
fn body<'used>() { let _: Option<&'used str> = None; }
fn bound<'used, T: Into<&'used str>>() {}
fn higher(_: impl for<'unused> Fn(u8)) {}
fn higher_kept(_: impl for<'used> Fn(&'used u8)) {}
impl<'unused> Widget {}
trait Contract {
    fn require<'unused>();
}
impl Contract for Widget {
    fn require<'unused>() {}
}
#[allow(clippy::extra_unused_lifetimes)]
fn suppressed_lifetime<'unused>() {}

const EXPLICIT: (&'static str, &[&'static str]) = ("", &[""]);
static STATIC_EXPLICIT: &'static str = "";
const ELIDED: &str = "";
const CALLABLE: fn(&'static str) = |_| {};
impl Widget {
    const ASSOCIATED: &'static str = "";
}
#[allow(clippy::redundant_static_lifetimes)]
const SUPPRESSED_STATIC: &'static str = "";
#[clippy::msrv = "1.16"]
fn old() {
    const ANCIENT: &'static str = "";
}

fn cancelled<T: Sized + ?Sized>(_: &T) {}
fn cancelled_where<T>(_: &T) where T: Sized, T: ?Sized {}
trait SizedTrait: Sized {}
trait InheritedSized: SizedTrait {}
fn inherited<T: ?Sized + InheritedSized>(_: &T) {}
fn cancelled_opaque(_: &(impl Sized + ?Sized)) {}
fn relaxed<T: ?Sized, U: Sized>(_: &T, _: &U) {}
#[allow(clippy::needless_maybe_sized)]
fn suppressed_sized<T: Sized + ?Sized>(_: &T) {}

fn repeated<T>() where T: Copy, T: Send, T: Sync {}
fn distinct_predicates<T, U>() where T: Copy, U: Send {}
fn repeats_inline<T: ?Sized>() where T: Send {}
fn repeated_wrapper<T>() where Vec<T>: Send, Vec<T>: Sync {}
fn distinct_wrappers<T, U>() where Vec<T>: Send, Vec<U>: Sync {}
#[allow(clippy::type_repetition_in_bounds)]
fn suppressed_repeat<T>() where T: Copy, T: Send {}

fn main() {}
"""

MULTIPLE = "clippy::multiple_bound_locations"
NAMES = {
    "clippy::needless_arbitrary_self_type",
    MULTIPLE,
    "clippy::extra_unused_lifetimes",
    "clippy::redundant_static_lifetimes",
    "clippy::needless_maybe_sized",
    "clippy::type_repetition_in_bounds",
}


def main():
    with TemporaryDirectory() as directory:
        scratch = Path(directory).resolve()
        paired = Counter()
        expected = driver(scratch, SOURCE, NAMES, paired_primary=(MULTIPLE, paired))
        if paired != Counter([(16, 27), (17, 43), (64, 38)]):
            raise ValueError(f"unexpected paired primary sites {paired}")
        observed = Counter(
            (site.lint.removeprefix("clippy::"), site.line, site.column, site.level)
            for site in locations(expected).elements()
        )
        pinned = Counter({
            ("needless_arbitrary_self_type", 5, 16, "warning"): 1,
            ("needless_arbitrary_self_type", 6, 19, "warning"): 1,
            ("needless_arbitrary_self_type", 8, 15, "error"): 1,
            ("multiple_bound_locations", 16, 10, "warning"): 1,
            ("multiple_bound_locations", 17, 23, "warning"): 1,
            ("multiple_bound_locations", 64, 19, "warning"): 1,
            ("extra_unused_lifetimes", 22, 12, "warning"): 1,
            ("extra_unused_lifetimes", 24, 9, "warning"): 1,
            ("extra_unused_lifetimes", 26, 23, "warning"): 1,
            ("extra_unused_lifetimes", 28, 6, "warning"): 1,
            ("extra_unused_lifetimes", 30, 16, "warning"): 1,
            ("redundant_static_lifetimes", 38, 19, "warning"): 1,
            ("redundant_static_lifetimes", 38, 35, "warning"): 1,
            ("redundant_static_lifetimes", 39, 26, "warning"): 1,
            ("needless_maybe_sized", 52, 25, "warning"): 1,
            ("needless_maybe_sized", 53, 49, "warning"): 1,
            ("needless_maybe_sized", 56, 17, "warning"): 1,
            ("needless_maybe_sized", 57, 39, "warning"): 1,
            ("type_repetition_in_bounds", 16, 27, "warning"): 1,
            ("type_repetition_in_bounds", 20, 38, "warning"): 1,
            ("type_repetition_in_bounds", 53, 46, "warning"): 1,
            ("type_repetition_in_bounds", 62, 33, "warning"): 1,
            ("type_repetition_in_bounds", 62, 42, "warning"): 1,
            ("type_repetition_in_bounds", 64, 38, "warning"): 1,
            ("type_repetition_in_bounds", 65, 46, "warning"): 1,
        })
        if observed != pinned:
            raise ValueError({"unexpected": observed - pinned, "missing": pinned - observed})
        root = package(scratch)
        original_report = check(root, SOURCE, NAMES, expected)
        changed = SOURCE.replace("fn consume(self: Self)", "fn consume(self)")
        changed_expected = driver(scratch, changed, NAMES, paired_primary=(MULTIPLE, Counter()))
        if locations(changed_expected).total() != locations(expected).total() - 1:
            raise ValueError("receiver edit must remove one diagnostic")
        changed_report = check(root, changed, NAMES, changed_expected)
        edits(root, (SOURCE, original_report), (changed, changed_report))


if __name__ == "__main__":
    main()
