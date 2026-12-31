"""Compare fallible identity controls and target edits with pinned Clippy."""
from pathlib import Path
import tempfile

from rule_controls import check, driver, edits, package, require

SOURCE = Path("corpus/clippy/ui/useless_conversion_try.rs")
LINT = "clippy::useless_conversion"
NAMES = [LINT]
EDIT = '''
fn edit_target(value: i64) -> i64 {
    value.try_into().unwrap()
}
'''

with tempfile.TemporaryDirectory(dir="scratch") as directory:
    folder = Path(directory).resolve()
    root = package(folder)
    text = SOURCE.read_text()
    original = text + EDIT
    expected = driver(folder, original, NAMES)
    require("fallible identity positive controls", 9,
            sum(count for (_, message), count in expected.items()
                if "useless conversion" in message))

    for clippy in (False, True):
        report = check(root, original, NAMES, expected, clippy=clippy)
        denied = driver(folder, original, NAMES,
                        options=("-Dclippy::useless_conversion",))
        denied_report = check(root, original, NAMES, denied, clippy=clippy,
                              options=("--deny", LINT))

        changed = original.replace("fn edit_target(value: i64) -> i64 {",
                                   "fn edit_target(value: i64) -> i32 {")
        changed_expected = driver(folder, changed, NAMES)
        if changed_expected == expected:
            raise ValueError("changing the target type did not change pinned findings")
        changed_report = check(root, changed, NAMES, changed_expected, clippy=clippy)
        edits(root, (original, report), (changed, changed_report), clippy=clippy)

        restored_expected = driver(folder, original, NAMES)
        restored_report = check(root, original, NAMES, restored_expected,
                                clippy=clippy)
        edits(root, (changed, changed_report), (original, restored_report),
              clippy=clippy)

    print("fallible identity controls, deny level, and target reversal matched")
