"""Check decimal integer-to-float identity casts against Clippy and served scans."""
from collections import Counter
from pathlib import Path
from tempfile import TemporaryDirectory

from edit_observations import compare_served
from rule_controls import BINARY, Finding, check, driver, edits, locations, package, require

LINT = "clippy::unnecessary_cast"
SOURCE = Path("corpus/typed/unnecessary_cast_float.rs").read_text()
EDITED = SOURCE.replace("100 as f32;", "16_777_217 as f32;", 1)
if EDITED == SOURCE:
    raise ValueError("missing the f32 precision-bound edit")

EXPECTED = Counter([
    Finding(LINT, "main.rs", 11, 5, "warning"),
    Finding(LINT, "main.rs", 12, 5, "warning"),
    Finding(LINT, "main.rs", 13, 5, "warning"),
    Finding(LINT, "main.rs", 14, 13, "warning"),
    Finding(LINT, "main.rs", 15, 13, "warning"),
    Finding(LINT, "main.rs", 16, 13, "warning"),
])
CHANGED = Counter(site for site in EXPECTED if site.line != 11)


def main() -> None:
    with TemporaryDirectory(dir="scratch") as directory:
        folder = Path(directory).resolve()
        original_driver = driver(folder, SOURCE, [LINT])
        require("six original literal casts", EXPECTED, locations(original_driver))
        changed_driver = driver(folder, EDITED, [LINT])
        require("edited original literal casts", CHANGED, locations(changed_driver))
        root = package(folder)
        for clippy in (False, True):
            original = check(root, SOURCE, [LINT], original_driver, clippy=clippy)
            changed = check(root, EDITED, [LINT], changed_driver, clippy=clippy)
            edits(root, (SOURCE, original), (EDITED, changed), clippy=clippy)
            compare_served(
                BINARY,
                root,
                folder / ("clippy-cache" if clippy else "native-cache"),
                root / "main.rs",
                [(SOURCE, original), (EDITED, changed), (SOURCE, original)],
                clippy=clippy,
            )
    print("six original sites, quiet controls, both profiles and served reversal matched")


if __name__ == "__main__":
    main()
