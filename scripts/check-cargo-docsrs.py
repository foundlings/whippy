"""Compare the original Cargo docsrs control with the pinned driver."""
from collections import Counter
from pathlib import Path
from tempfile import TemporaryDirectory

from nagz_differential import Finding
from rule_controls import check, driver, edits, locations, package, require

LINT = "unexpected_cfgs"
SOURCE = '#![allow(dead_code)]\n#![warn(unexpected_cfgs)]\n\n#[cfg_attr(docsrs, doc = "Generated docs")]\nfn documented() {}\n\n#[cfg(docsr)]\nfn misspelled() {}\n\n#[cfg(docsrs = "unsupported")]\nfn valued() {}\n\nfn main() {}\n'
SPANS = [(7, 7), (10, 7)]
SOURCE_EDIT = ('cfg(docsr)', 'cfg(docsrs)')
AFTER_SPANS = [(10, 7)]
OPTIONS = ('--check-cfg=cfg(docsrs,test)',)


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
