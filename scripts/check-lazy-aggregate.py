"""Compare eager Option fallbacks with aggregate literals."""
from collections import Counter
from pathlib import Path
from tempfile import TemporaryDirectory

from rule_controls import Finding, check, driver, locations, package, require


def main():
    lint = "clippy::unnecessary_lazy_evaluations"
    source = Path("corpus/typed/lazy_aggregate.rs").read_text()
    expected = Counter(Finding(lint, "main.rs", line, column, "warning")
                       for line, column in ((5, 5), (9, 13)))
    with TemporaryDirectory() as directory:
        root = Path(directory)
        reference = driver(root, source, {lint})
        require("pinned Clippy primary locations and levels", expected, locations(reference))
        check(package(root), source, {lint}, reference, clippy=True)


if __name__ == "__main__":
    main()
