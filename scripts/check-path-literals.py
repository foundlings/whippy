"""Compare original Path::join literal-borrow controls with Whippy."""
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
        edited = text.replace('join(&"child")', 'join("child")', 1)
        edited_expected = driver(directory, edited, {LINT})
        require("served reversal findings", 1, sum(edited_expected.values()))
        for clippy in (False, True):
            report = check(root, text, {LINT}, expected, clippy=clippy)
            after = check(root, edited, {LINT}, edited_expected, clippy=clippy)
            compare_served(
                BINARY,
                root,
                directory / f"cache-{clippy}",
                root / "main.rs",
                [(text, report), (edited, after), (text, report)],
                clippy=clippy,
            )
    print("Original Path::join literal-borrow controls and served reversal matched.")


if __name__ == "__main__":
    main()
