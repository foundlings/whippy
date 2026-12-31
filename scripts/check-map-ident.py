"""Compare original Option map_or_else identity controls with pinned Clippy."""
from collections import Counter
from pathlib import Path
import tempfile

from edit_observations import compare_served
from nagz_differential import Finding, require
from rule_controls import BINARY, check, driver, locations, package

LINT = "clippy::unnecessary_option_map_or_else"
SOURCE = Path("corpus/typed/unnecessary_option_map_or_else_forwarding.rs").read_text()
EDITED = SOURCE.replace(
    "direct.map_or_else(|| 0, |value| value); // hit:direct.map_or_else",
    "direct.map_or_else(|| 0, |value| value + 1); // clean:served-repair",
    1,
)


def expected(text, level):
    rows = Counter()
    for index, line in enumerate(text.splitlines(), 1):
        marker = line.partition("//")[2].strip()
        if marker.startswith("hit:"):
            needle = marker.removeprefix("hit:")
            start = line.partition("//")[0].find(needle)
            if start < 0:
                raise ValueError((index, needle, line))
            rows[Finding(LINT, "main.rs", index, start + 1, level)] += 1
    if not rows:
        raise ValueError("positive controls must not be empty")
    return rows


def require_negative_controls(text):
    controls = {line.partition("//")[2].strip() for line in text.splitlines()}
    required = {
        "clean:changed",
        "clean:shadowed-temporary",
        "clean:tuple-components-changed",
        "clean:side-effect",
        "clean:custom-identity",
        "clean:same-name-method",
        "clean:coercion",
        "clean:allowed",
        "clean:expected",
        "clean:served-repair",
    }
    if not required <= controls:
        raise ValueError(("missing negative controls", required - controls))


def at_level(text, level):
    if level == "warn":
        return text
    if level == "deny":
        return text.replace("#![warn(clippy::unnecessary_option_map_or_else)]",
                            "#![deny(clippy::unnecessary_option_map_or_else)]", 1)
    raise ValueError(level)


with tempfile.TemporaryDirectory(dir="scratch") as directory:
    folder = Path(directory).resolve()
    root = package(folder)
    require_negative_controls(EDITED)
    for profile in ("native", "clippy"):
        for level in ("warn", "deny"):
            original_text = at_level(SOURCE, level)
            edited_text = at_level(EDITED, level)
            expected_level = "warning" if level == "warn" else "error"
            original_expected = expected(original_text, expected_level)
            edited_expected = expected(edited_text, expected_level)
            if sum(original_expected.values()) != 8 or sum(edited_expected.values()) != 7:
                raise ValueError(("positive count", profile, level,
                                  sum(original_expected.values()), sum(edited_expected.values())))
            pinned = driver(folder, original_text, {LINT})
            edited_pinned = driver(folder, edited_text, {LINT})
            require("pinned original locations and levels", original_expected, locations(pinned))
            require("pinned edited locations and levels", edited_expected, locations(edited_pinned))
            original = check(root, original_text, {LINT}, pinned, clippy=profile == "clippy")
            edited = check(root, edited_text, {LINT}, edited_pinned, clippy=profile == "clippy")
            compare_served(BINARY, root, folder / f"cache-{profile}-{level}", root / "main.rs",
                           [(original_text, original), (edited_text, edited),
                            (original_text, original)], clippy=profile == "clippy")
    print("Option map_or_else identity controls and served repair reversal match in both profiles",
          flush=True)
