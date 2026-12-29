"""Check signed remainder diagnostics with both zero-comparison policies."""
from collections import Counter
from pathlib import Path
from tempfile import TemporaryDirectory

from rule_controls import Finding, check, driver, locations, package, require

LINT = "clippy::modulo_arithmetic"
TEXT = Path("corpus/typed/modulo_integral.rs").read_text()
DEFAULT_SITES = [(5, 5), (6, 6), (6, 13), (6, 21), (33, 18), (33, 53)]


def main():
    with TemporaryDirectory() as temporary:
        controls = []
        for allow_zero in (True, False):
            directory = Path(temporary) / str(allow_zero)
            directory.mkdir()
            root = package(directory)
            config = f"allow-comparison-to-zero = {str(allow_zero).lower()}\n"
            (directory / "clippy.toml").write_text(config)
            (root / "clippy.toml").write_text(config)
            sites = DEFAULT_SITES if allow_zero else [*DEFAULT_SITES, (33, 6), (33, 38)]
            expected = Counter(Finding(LINT, "main.rs", line, column, "warning")
                               for line, column in sites)
            reference = driver(directory, TEXT, {LINT})
            require("pinned Clippy primary locations and levels", expected, locations(reference))
            controls.append((root, reference))
        for root, reference in controls:
            check(root, TEXT, {LINT}, reference, clippy=True)


if __name__ == "__main__":
    main()
