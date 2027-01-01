"""Check written cases, default silence and served reversals against pinned Clippy."""
from collections import Counter
from pathlib import Path
from tempfile import TemporaryDirectory

from ordered_controls import reversal
from rule_controls import check, driver, package, require

LINT = "clippy::unnecessary_join"
SOURCE = """#![warn(clippy::unnecessary_join)]
fn main() {
    let _ = (0..3).map(|n| n.to_string()).collect::<Vec<_>>().join("");
    let _ = ["a".to_owned()].into_iter().collect::<Vec<String>>().join(r"");
    let _ = ["a"].into_iter().collect::<Vec<_>>().join("");
    let _ = ["a".to_owned()].into_iter().collect::<Vec<_>>().join(",");
    let v = vec!["a".to_owned()];
    let _ = v.join("");
    #[allow(clippy::unnecessary_join)]
    let _ = v.into_iter().collect::<Vec<_>>().join("");
}
mod shadow {
    trait Custom { fn join(self, sep: &str) -> usize; }
    impl Custom for Vec<String> { fn join(self, _: &str) -> usize { self.len() } }
    fn check() {
        let _: usize = ["sample".to_owned()].into_iter().collect::<Vec<_>>().join("");
    }
}
"""


def main():
    changed = SOURCE.replace('join("")', 'join("-")', 1)
    reversal(LINT, SOURCE, (3, 4), changed, (4,), applicability="MachineApplicable")
    default = SOURCE.split("\n", 1)[1]
    with TemporaryDirectory(dir="scratch") as directory:
        folder = Path(directory).resolve()
        root = package(folder)
        require("driver default silence", Counter(), driver(folder, default, {LINT}))
        check(root, default, {LINT}, Counter())


if __name__ == "__main__":
    main()
