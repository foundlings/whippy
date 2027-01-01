"""Compare same_name_method findings, multiplicity, and default silence."""
from collections import Counter
from pathlib import Path
from tempfile import TemporaryDirectory

from ordered_controls import reversal
from rule_controls import check, driver, package, require

LINT = "clippy::same_name_method"
SOURCE = """#![warn(clippy::same_name_method)]
#![allow(dead_code)]
trait First { fn shared(&self); fn defaulted(&self) {} }
trait Second { fn shared(&self) {} }
struct Target;
impl Target {
    fn shared(&self) {} // primary
    fn defaulted(&self) {} // primary
}
impl First for Target { fn shared(&self) {} }
impl Second for Target {}
struct Other;
impl Other { fn shared(&self) {} // primary
}
impl First for Other { fn shared(&self) {} }
trait Only { type Item; fn isolated(&self) {} }
struct TraitOnly;
impl Only for TraitOnly { type Item = (); }
impl TraitOnly { fn unrelated(&self) {} }
struct Allowed;
impl First for Allowed { fn shared(&self) {} }
impl Allowed { #[allow(clippy::same_name_method)] fn shared(&self) {} }
struct Prior;
impl First for Prior { fn shared(&self) {} }
impl Second for Prior {}
impl Prior { fn shared(&self) {} }
fn main() {}
"""


def main():
    changed = SOURCE.replace("fn shared(&self) {} // primary", "fn different(&self) {} // primary", 1)
    reversal(LINT, SOURCE, (7, 7, 8, 13, 26), changed, (8, 13, 26), applicability=None)
    with TemporaryDirectory(dir="scratch") as temporary:
        folder = Path(temporary).resolve()
        root = package(folder)
        quiet = SOURCE.replace("#![warn(clippy::same_name_method)]\n", "")
        expected = driver(folder, quiet, {LINT})
        require("pinned default silence", Counter(), expected)
        check(root, quiet, {LINT}, expected, clippy=True)


if __name__ == "__main__":
    main()
