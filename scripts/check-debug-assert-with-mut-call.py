"""Compare original debug assertion mutation controls with pinned Clippy."""
from collections import Counter
from pathlib import Path
import tempfile

from edit_observations import compare_served
from nagz_differential import Finding, require
from rule_controls import BINARY, check, driver, locations, package

LINT = "clippy::debug_assert_with_mut_call"
SOURCE = Path("corpus/typed/debug_assert_with_mut_call.rs").read_text()
EDITED = SOURCE.replace("item.touch()); // hit:item", "item.peek()); // clean:shared-receiver", 1)
UNRESOLVED_SOURCE = Path("corpus/typed/debug_assert_with_mut_call_unresolved.rs").read_text()


def expected(text, level):
    rows = Counter()
    for index, line in enumerate(text.splitlines(), 1):
        marker = line.partition("//")[2].strip()
        if not marker.startswith("hit:"):
            continue
        needle = marker.removeprefix("hit:")
        start = line.find(needle)
        if start < 0:
            raise ValueError((index, needle, line))
        rows[Finding(LINT, "main.rs", index, start + 1, level)] += 1
    if not rows:
        raise ValueError("positive controls must not be empty")
    return rows


def require_negative_controls(text):
    controls = {line.partition("//")[2].strip() for line in text.splitlines()}
    required = {"clean:shared", "clean:indexing", "clean:format", "clean:outside",
                "clean:shadowed", "clean:allowed"}
    if not required <= controls:
        raise ValueError(("missing negative controls", required - controls))


def at_level(text, level):
    if level == "warn":
        return text
    if level == "deny":
        return text.replace("#![warn(clippy::debug_assert_with_mut_call)]",
                            "#![deny(clippy::debug_assert_with_mut_call)]", 1)
    raise ValueError(level)


def require_unresolved(report):
    gaps = [gap for gap in report["configuration_gaps"]
            if gap["kind"] == "unexpanded" and gap["path"] == "main.rs"
            and gap["name"] == LINT and gap["reason"] == "unresolved"]
    if not gaps:
        raise ValueError(("missing unresolved lint evidence", report["configuration_gaps"]))
    if len(gaps) != 1 or gaps[0]["count"] != 1:
        raise ValueError(("unexpected unresolved lint count", gaps))
    return gaps


with tempfile.TemporaryDirectory(dir="scratch") as directory:
    folder = Path(directory).resolve()
    root = package(folder)
    require_negative_controls(SOURCE)
    for profile in ("native", "clippy"):
        for level in ("warn", "deny"):
            original_text = at_level(SOURCE, level)
            edited_text = at_level(EDITED, level)
            original_expected = expected(original_text, "warning" if level == "warn" else "error")
            edited_expected = expected(edited_text, "warning" if level == "warn" else "error")
            if sum(original_expected.values()) != 12 or sum(edited_expected.values()) != 11:
                raise ValueError(("positive count", profile, level,
                                  sum(original_expected.values()), sum(edited_expected.values())))
            pinned = driver(folder, original_text, {LINT})
            edited_pinned = driver(folder, edited_text, {LINT})
            require("pinned original locations and levels", original_expected, locations(pinned))
            require("pinned edited locations and levels", edited_expected, locations(edited_pinned))
            original = check(root, original_text, {LINT}, pinned,
                             clippy=profile == "clippy")
            edited = check(root, edited_text, {LINT}, edited_pinned,
                           clippy=profile == "clippy")
            compare_served(BINARY, root, folder / f"cache-{profile}-{level}", root / "main.rs",
                           [(original_text, original), (edited_text, edited),
                            (original_text, original)], clippy=profile == "clippy")
            unresolved_report = check(root, at_level(UNRESOLVED_SOURCE, level), {LINT}, Counter(),
                                      clippy=profile == "clippy")
            print("unresolved answers", profile, level,
                  require_unresolved(unresolved_report), flush=True)
    print("debug_assert_with_mut_call controls matched and receiver edit reversed in both profiles",
          flush=True)
