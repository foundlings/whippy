"""Compare primitive source origins with both Clippy profiles and served reversals."""
from collections import Counter
from pathlib import Path
from tempfile import TemporaryDirectory

from edit_observations import compare_served
from rule_controls import BINARY, Finding, check, driver, edits, locations, package, require

LINT = "clippy::unnecessary_cast"
SOURCE = Path("corpus/typed/unnecessary_cast_source.rs").read_text()
EDITED = SOURCE.replace("renamed_value as u32", "renamed_value as u64")
if EDITED == SOURCE:
    raise ValueError("served edit marker was not found")

EXPECTED = Counter([
    Finding(LINT, "main.rs", 21, 5, "warning"),
    Finding(LINT, "main.rs", 24, 5, "warning"),
])
CHANGED = Counter([Finding(LINT, "main.rs", 21, 5, "warning")])


def main() -> None:
    with TemporaryDirectory(dir="scratch") as directory:
        folder = Path(directory).resolve()
        original_driver = driver(folder, SOURCE, [LINT])
        require("two original Clippy cast sites", EXPECTED, locations(original_driver))
        changed_driver = driver(folder, EDITED, [LINT])
        require("edited original Clippy cast sites", CHANGED, locations(changed_driver))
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
    print("two driver sites, alias exclusion, both profiles and served reversal matched")


if __name__ == "__main__":
    main()
