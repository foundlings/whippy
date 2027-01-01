"""Compare original inline manual ilog2 controls with pinned Clippy."""
from collections import Counter
from pathlib import Path
from tempfile import TemporaryDirectory

from ordered_controls import reversal
from rule_controls import driver, package, require

LINT = "clippy::manual_ilog2"

SOURCE = '''#![warn(clippy::manual_ilog2)]
#![expect(clippy::unnecessary_operation)]
fn f(a: u32, b: u64) {
    let _ = 0;
    let _ = 0;
    let _ = 0;
    let _ = 0;
    31 - a.leading_zeros();
    a.ilog(2);
    let _ = 0;
    63 - b.leading_zeros();
    let _ = 64 - b.leading_zeros();
    let _ = 31 - (a as i32).leading_zeros();
    let _ = 31_i64 - a.leading_zeros() as i64;
    let _ = a.ilog(3);
    const TWO: u32 = 2;
    let _ = a.ilog(TWO);
}
fn main() {}
'''

DEFAULT = '''fn f(a: u32) {
    let _ = 31 - a.leading_zeros();
    let _ = a.ilog(2);
}
fn main() {}
'''


def main():
    with TemporaryDirectory(dir="scratch") as temporary:
        folder = Path(temporary).resolve()
        package(folder)
        findings = driver(folder, SOURCE, {LINT})
        require("pinned positive lines", Counter({8: 1, 9: 1, 11: 1}),
                Counter(site.line for (site, _), count in findings.items() for _ in range(count)))
        for changed, remaining in (
            (SOURCE.replace("31 - a.leading_zeros()", "a.ilog2()", 1), (9, 11)),
            (SOURCE.replace("a.ilog(2)", "a.ilog2()", 1), (8, 11)),
            (SOURCE.replace("63 - b.leading_zeros()", "b.ilog2()", 1), (8, 9)),
        ):
            reversal(LINT, SOURCE, (8, 9, 11), changed, remaining,
                     applicability="MachineApplicable")
        require("pinned default silence", Counter(), driver(folder, DEFAULT, {LINT}))


if __name__ == "__main__":
    main()
