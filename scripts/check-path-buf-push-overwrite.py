"""Check written cases, default silence and served reversals against pinned Clippy."""
from collections import Counter
from pathlib import Path
from tempfile import TemporaryDirectory

from ordered_controls import reversal
from rule_controls import check, driver, package, require

LINT = "clippy::path_buf_push_overwrite"
SOURCE = """#![warn(clippy::path_buf_push_overwrite)]
use std::path::PathBuf as Buffer;
struct Local;
impl Local { fn push(self, _: &str) {} }
fn main() {
    let mut path = Buffer::new();
    path.push("/cache");
    path.push(r"///tmp");
    path.push("/");
    path.push("tmp");
    let absolute = "/tmp";
    path.push(absolute);
    Local.push("/tmp");
    #[allow(clippy::path_buf_push_overwrite)]
    path.push("/quiet");
}
"""


def main():
    changed = SOURCE.replace('"/cache"', '"cache"', 1)
    reversal(LINT, SOURCE, (7, 8, 9), changed, (8, 9), applicability="MaybeIncorrect")
    default = SOURCE.split("\n", 1)[1]
    with TemporaryDirectory(dir="scratch") as directory:
        folder = Path(directory).resolve()
        root = package(folder)
        require("driver default silence", Counter(), driver(folder, default, {LINT}))
        check(root, default, {LINT}, Counter())


if __name__ == "__main__":
    main()
