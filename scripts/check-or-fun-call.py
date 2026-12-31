"""Compare selected direct or_fun_call cases with pinned Clippy and Whippy."""
from collections import Counter
from pathlib import Path
from tempfile import TemporaryDirectory

from edit_observations import compare_served
from nagz_differential import Finding, require
from rule_controls import BINARY, check, driver, locations, package

LINT = "clippy::or_fun_call"
SOURCE = Path("corpus/clippy/ui/or_fun_call.rs")
SELECTED = Counter(
    Finding(LINT, "main.rs", line, column, "warning")
    for line, column in [
        (50, 22), (58, 21), (62, 14), (66, 19), (94, 18), (106, 21),
        (164, 35), (293, 25), (295, 25), (438, 19), (440, 19),
        (454, 15), (464, 15), (474, 15),
    ]
)
QUIET_LINES = {47, 54, 70, 74, 78, 82, 86, 90, 98, 102, 143, 155, 156, 157, 158, 159, 160, 161, 162}


def selected_driver(directory, text, *, selected=SELECTED, level="warning", options=()):
    original = driver(directory, text, {LINT}, options=options)
    expected = Counter(
        Finding(item.lint, item.path, item.line, item.column, level)
        for item in selected
    )
    if expected.total() == 0:
        raise ValueError("selected control count must be nonzero")
    actual = Counter(
        site
        for site, _message in original
        if site.path == "main.rs"
        and (site.line, site.column) in {(item.line, item.column) for item in expected}
    )
    require("pinned selected starts, levels and multiplicities", expected, actual)
    quiet = Counter(
        site
        for site, _message in original
        if site.path == "main.rs" and site.line in QUIET_LINES
    )
    require("pinned quiet controls", Counter(), quiet)
    return expected


def main():
    text = SOURCE.read_text()
    with TemporaryDirectory(dir="scratch") as temporary:
        directory = Path(temporary).resolve()
        root = package(directory)
        selected_driver(directory, text)
        denied_expected = selected_driver(
            directory, text, level="error", options=("-Dwarnings",)
        )
        edited = text.replace(
            "with_constructor.unwrap_or(make());",
            "with_constructor.unwrap_or_else(make);",
            1,
        )
        if edited == text:
            raise ValueError("missing served edit control")
        edited_selected = SELECTED - Counter([Finding(LINT, "main.rs", 50, 22, "warning")])
        edited_expected = selected_driver(directory, edited, selected=edited_selected)
        for clippy in (False, True):
            before = check(root, text, {LINT}, SELECTED, clippy=clippy)
            check(
                root, text, {LINT}, Counter(
                    Finding(item.lint, item.path, item.line, item.column, "error")
                    for item in SELECTED
                ), clippy=clippy, options=("-Dwarnings",),
            )
            after = check(root, edited, {LINT}, edited_expected, clippy=clippy)
            compare_served(
                BINARY,
                root,
                directory / f"cache-{clippy}",
                root / "main.rs",
                [(text, before), (edited, after), (text, before)],
                clippy=clippy,
            )
        if denied_expected.total() != SELECTED.total():
            raise ValueError(("driver deny selected count", SELECTED.total(), denied_expected.total()))
    print("Fourteen selected starts and quiet controls matched pinned Clippy.")


if __name__ == "__main__":
    main()
