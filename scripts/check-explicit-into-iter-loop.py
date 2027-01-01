"""Compare direct standard IntoIterator loops with pinned Clippy and served scans."""
from collections import Counter
from pathlib import Path
from tempfile import TemporaryDirectory

from nagz_differential import require
from rule_controls import check, driver, edits, package

NAME = "clippy::explicit_into_iter_loop"
NAMES = {NAME}
SCOPED_LINES = {9, 23, 27, 36, 49, 53}
SOURCE = '''#![warn(clippy::explicit_into_iter_loop)]

fn main() {
    // Issue #4958
    fn _takes_iterator<T>(iterator: &T)
    where
        for<'a> &'a T: IntoIterator<Item = &'a String>,
    {
        for _ in iterator.into_iter() {}
        //~^ explicit_into_iter_loop
    }

    struct T;
    impl IntoIterator for &T {
        type Item = ();
        type IntoIter = std::vec::IntoIter<Self::Item>;
        fn into_iter(self) -> Self::IntoIter {
            unimplemented!()
        }
    }

    let mut t = T;
    for _ in t.into_iter() {}
    //~^ explicit_into_iter_loop

    let r = &t;
    for _ in r.into_iter() {}
    //~^ explicit_into_iter_loop

    // No suggestion for this.
    // We'd have to suggest `for _ in *rr {}` which is less clear.
    let rr = &&t;
    for _ in rr.into_iter() {}

    let mr = &mut t;
    for _ in mr.into_iter() {}
    //~^ explicit_into_iter_loop

    struct U;
    impl IntoIterator for &mut U {
        type Item = ();
        type IntoIter = std::vec::IntoIter<Self::Item>;
        fn into_iter(self) -> Self::IntoIter {
            unimplemented!()
        }
    }

    let mut u = U;
    for _ in u.into_iter() {}
    //~^ explicit_into_iter_loop

    let mr = &mut u;
    for _ in mr.into_iter() {}
    //~^ explicit_into_iter_loop

    // Issue #6900
    struct S;
    impl S {
        #[allow(clippy::should_implement_trait)]
        pub fn into_iter<T>(self) -> I<T> {
            unimplemented!()
        }
    }

    struct I<T>(T);
    impl<T> Iterator for I<T> {
        type Item = T;
        fn next(&mut self) -> Option<Self::Item> {
            unimplemented!()
        }
    }

    for _ in S.into_iter::<u32>() {}
}

fn issue14630() {
    macro_rules! mac {
        (into_iter $e:expr) => {
            $e.into_iter()
        };
    }

    for _ in dbg!([1, 2]).into_iter() {}
    //~^ explicit_into_iter_loop

    for _ in mac!(into_iter [1, 2]) {}
}
'''


def main():
    with TemporaryDirectory(prefix="whippy-explicit-into-iter-loop-", dir="scratch") as temporary:
        folder = Path(temporary).resolve()
        root = package(folder)
        for level in ("warn", "deny", "allow"):
            source = SOURCE.replace("#![warn(clippy::explicit_into_iter_loop)]",
                                    f"#![{level}(clippy::explicit_into_iter_loop)]", 1)
            reference = Counter({
                (site, message): count
                for (site, message), count in driver(folder, source, NAMES).items()
                if site.line in SCOPED_LINES
            })
            observed = Counter((site.line, site.level) for site in reference.elements())
            expected = Counter()
            if level != "allow":
                severity = "warning" if level == "warn" else "error"
                expected = Counter({(line, severity): 1 for line in SCOPED_LINES})
            actual = Counter((site.line, site.level) for site in observed.elements())
            require((level, "pinned primary locations"), expected, actual)
            report = check(root, source, NAMES, reference)
            if level == "warn":
                edited = source.replace("for _ in t.into_iter()", "for _ in &t", 1)
                edited_reference = Counter({
                    (site, message): count
                    for (site, message), count in driver(folder, edited, NAMES).items()
                    if site.line in SCOPED_LINES
                })
                edited_report = check(root, edited, NAMES, edited_reference)
                edits(root, (source, report), (edited, edited_report))
    print("Explicit IntoIterator loop levels and primary locations matched.")


if __name__ == "__main__":
    main()
