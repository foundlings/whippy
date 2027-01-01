"""Check the configured slice pattern limit at and just above an index."""
from pathlib import Path
from tempfile import TemporaryDirectory

from ordered_controls import compare
from rule_controls import package

LINT = "clippy::index_refutable_slice"
SOURCE = """#![warn(clippy::index_refutable_slice)]
fn read(input: Option<&[u32]>) {
    if let Some(values) = input {
        let _ = &values[2];
    }
}
fn main() {}
"""


def main():
    with TemporaryDirectory(dir="scratch") as directory:
        folder = Path(directory).resolve()
        root = package(folder)
        for limit in (2, 3, 2):
            for base in (folder, root):
                (base / "clippy.toml").write_text(
                    f"max-suggested-slice-pattern-length = {limit}\n")
            compare(folder, root, LINT, SOURCE, (3,) if limit == 3 else (),
                    companions=0, applicability=("MaybeIncorrect",) * 2)


if __name__ == "__main__":
    main()
