"""Compare original Path::join literal-borrow controls with Whippy."""
from collections import Counter
from pathlib import Path
from tempfile import TemporaryDirectory

from edit_observations import compare_served
from nagz_differential import require
from rule_controls import BINARY, check, driver, package

LINT = "clippy::needless_borrows_for_generic_args"
SOURCE = Path("corpus/typed/needless_borrows_for_generic_args_path_join.rs")


def main():
    text = SOURCE.read_text()
    with TemporaryDirectory(dir="scratch") as temporary:
        directory = Path(temporary).resolve()
        root = package(directory)
        expected = driver(directory, text, {LINT})
        require("original Path::join findings", 2, sum(expected.values()))
        for clippy in (False, True):
            report = check(root, text, {LINT}, expected, clippy=clippy)
            edited = report
            compare_served(
                BINARY,
                root,
                directory / f"cache-{clippy}",
                root / "main.rs",
                [(text, report), (text, edited)],
                clippy=clippy,
            )
    print("Original Path::join literal-borrow controls and served reversal matched.")


if __name__ == "__main__":
    main()
