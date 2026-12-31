"""Compare typed receiver-parameter controls with pinned Clippy."""
from collections import Counter
from pathlib import Path
import tempfile

from edit_observations import compare_served
from nagz_differential import Finding, require
from rule_controls import BINARY, check, driver, locations, package

LINT = "clippy::unnecessary_mut_passed"
SOURCE = Path("corpus/typed/unnecessary_mut_passed_parameters.rs").read_text()
EDITED = SOURCE.replace("(&mut reader).idle(); // hit:(&mut reader)",
                         "reader.idle(); // clean:served-repair", 1)


def expected(text, level):
    rows = Counter()
    for index, line in enumerate(text.splitlines(), 1):
        marker = line.partition("//")[2].strip()
        if not marker.startswith("hit:"):
            continue
        for needle in marker.removeprefix("hit:").split("|"):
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
        "clean:mutable-receiver",
        "clean:mutable-argument",
        "clean:raw-mutable-pointer",
        "clean:shared-input",
        "clean:other-same-name",
        "clean:parameter-shadowed",
        "clean:tuple-shadowed",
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
        return text.replace("#![warn(clippy::unnecessary_mut_passed)]",
                            "#![deny(clippy::unnecessary_mut_passed)]", 1)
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
            if sum(original_expected.values()) != 6 or sum(edited_expected.values()) != 5:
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
    print("typed receiver-parameter controls match and served repair reverses in both profiles",
          flush=True)
