"""Compare same_name_method findings, multiplicity, and default silence."""
from collections import Counter
from pathlib import Path
from tempfile import TemporaryDirectory

from ordered_controls import reversal
from rule_controls import driver, package, require

LINT = "clippy::same_name_method"
SOURCE = """#![warn(clippy::same_name_method)]
#![allow(dead_code)]
trait First { fn shared(&self); fn defaulted(&self) {} }
trait Second { fn shared(&self) {} }
struct Target;
impl First for Target { fn shared(&self) {} }
impl Second for Target {}
impl Target {
    fn shared(&self) {} // primary
    fn defaulted(&self) {} // primary
}
struct Other;
impl First for Other { fn shared(&self) {} }
impl Other { fn shared(&self) {} // primary
}
trait Only { fn isolated(&self) {} }
struct TraitOnly;
impl Only for TraitOnly {}
impl TraitOnly { fn unrelated(&self) {} }
"""


def main():
    changed = SOURCE.replace("fn shared(&self) {} // primary", "fn different(&self) {} // primary", 1)
    reversal(LINT, SOURCE, (9, 9, 10, 14), changed, (10, 14), applicability=None)
    with TemporaryDirectory(dir="scratch") as temporary:
        folder = Path(temporary).resolve()
        root = package(folder)
        quiet = SOURCE.replace("#![warn(clippy::same_name_method)]\n", "")
        require("default silence", Counter(), driver(folder, quiet, {LINT}))


if __name__ == "__main__":
    main()
