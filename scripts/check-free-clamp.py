"""Compare integer clamps using aliased and shadowed free functions."""
from collections import Counter
from pathlib import Path
from tempfile import TemporaryDirectory

from rule_controls import Finding, check, driver, locations, package, require


def main():
    lint = "clippy::manual_clamp"
    source = Path("corpus/typed/manual_clamp_free.rs").read_text()
    equal = Finding(lint, "main.rs", 24, 5, "warning")
    expected = Counter(Finding(lint, "main.rs", line, 9, "warning") for line in range(12, 20))
    expected[equal] += 1
    with TemporaryDirectory() as directory:
        root = Path(directory)
        reference = driver(root, source, {lint})
        require("pinned Clippy primary locations and levels", expected, locations(reference))
        target = package(root)
        check(target, source, {lint}, reference, clippy=True)
        native = Counter({key: count for key, count in reference.items() if key[0] != equal})
        check(target, source, {lint}, native)


if __name__ == "__main__":
    main()
