"""Compare configured identifier-length messages with pinned Clippy."""
from pathlib import Path
import tempfile

from rule_controls import check, driver, package

LINT = "clippy::min_ident_chars"
SOURCE = """#![warn(clippy::min_ident_chars)]
#![allow(unused_variables)]
fn main() {
    let q = 0;
    let é = 0;
    let ab = 0;
    let abc = 0;
    let abcd = 0;
    let abcde = 0;
    let x = 0;
}
"""


def main():
    with tempfile.TemporaryDirectory(dir="scratch") as folder:
        reference = Path(folder).resolve()
        root = package(reference)
        for threshold, count in ((1, 2), (2, 3), (4, 5)):
            config = f'min-ident-chars-threshold = {threshold}\nallowed-idents-below-min-chars = ["x"]\n'
            for workspace in (reference, root):
                (workspace / "clippy.toml").write_text(config)
            expected = driver(reference, SOURCE, {LINT})
            if {site.line for site, _ in expected} != set(range(4, 4 + count)) or expected.total() != count:
                raise ValueError(expected)
            check(root, SOURCE, {LINT}, expected, messages=True, clippy=True)
    print("Identifier length messages matched the pinned driver at all three thresholds.")


if __name__ == "__main__":
    main()
