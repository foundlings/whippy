"""Compare the original unreachable statement control with the pinned driver."""
from collections import Counter
from pathlib import Path
from tempfile import TemporaryDirectory

from nagz_differential import Finding
from rule_controls import check, driver, edits, locations, package, require

LINT = "unreachable_code"
SOURCE = '#![allow(dead_code, unused_variables)]\n#![warn(unreachable_code)]\n\nfn local_item() -> u32 {\n    return helper();\n    fn helper() -> u32 { 1 }\n}\n\nfn after_item() -> u32 {\n    return helper();\n    fn helper() -> u32 { 1 }\n    let obsolete = 5;\n}\n\nfn main() {}\n'
SPANS = [(12, 5)]
SOURCE_EDIT = ('    let obsolete = 5;\n', '')
AFTER_SPANS = []
OPTIONS = ()


def pinned(folder, source, severity, spans):
    observed = driver(folder, source, {LINT}, options=OPTIONS, compiler='rustc')
    expected = Counter(Finding(LINT, "main.rs", line, column, severity)
                       for line, column in spans)
    require("pinned original diagnostic sites", expected, locations(observed))
    return observed


def main():
    with TemporaryDirectory(dir="scratch") as temporary:
        folder = Path(temporary).resolve()
        root = package(folder)
        for level, severity in (("warn", "warning"), ("deny", "error"), ("allow", "warning")):
            source = SOURCE.replace("#![warn(", f"#![{level}(")
            reference = pinned(folder, source, severity, SPANS if level != "allow" else ())
            for compat in (False, True):
                check(root, source, {LINT}, reference, clippy=compat)
        original, edited = SOURCE_EDIT
        assert SOURCE.count(original) == 1
        changed = SOURCE.replace(original, edited)
        before = pinned(folder, SOURCE, "warning", SPANS)
        after = pinned(folder, changed, "warning", AFTER_SPANS)
        for compat in (False, True):
            initial = check(root, SOURCE, {LINT}, before, clippy=compat)
            final = check(root, changed, {LINT}, after, clippy=compat)
            edits(root, (SOURCE, initial), (changed, final), clippy=compat)


if __name__ == "__main__":
    main()
