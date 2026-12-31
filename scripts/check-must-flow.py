"""Compare original must-use controls with the pinned Clippy driver."""
from collections import Counter
from pathlib import Path
from tempfile import TemporaryDirectory

from nagz_differential import Finding, require
from rule_controls import check, driver, edits, locations, package

SOURCE = Path("corpus/typed/must_flow.rs").read_text()
NAMES = {"clippy::double_must_use"}
POSITIVE = ("active_first", "active_cfg_first", "active_cfg_last", "imported_control_flow")


def expected(level="warning", source=SOURCE, positive=POSITIVE):
    lines = source.splitlines()
    return Counter(
        Finding("clippy::double_must_use", "main.rs", next(
            index for index, line in enumerate(lines, 1) if line.startswith("fn " + name + "(")), 1, level)
        for name in positive
    )


def main():
    with TemporaryDirectory(dir="scratch") as folder:
        directory = Path(folder).resolve()
        root = package(directory)
        unit = '#[must_use = "inspect the result"]\npub fn unit() {}\nfn main() {}\n'
        unit_names = {"clippy::must_use_unit"}
        recorded = driver(directory, unit, unit_names)
        require("reasoned must-use unit", Counter([
            Finding("clippy::must_use_unit", "main.rs", 2, 1, "warning")
        ]), locations(recorded))
        check(root, unit, unit_names, recorded, clippy=True)
        changed_payload = SOURCE.replace(", Signal> {", ", u8> {").replace(
            "ControlFlow::Continue(Signal)", "ControlFlow::Continue(1)")
        changed_predicate = SOURCE.replace("cfg_attr(all(), must_use, deprecated)",
                                           "cfg_attr(any(), must_use, deprecated)")
        cases = [(SOURCE, POSITIVE), (changed_payload, POSITIVE[:-1]),
                 (changed_predicate, (POSITIVE[0], *POSITIVE[2:]))]
        for attribute in ("allow", "expect"):
            suppressed = SOURCE.replace("#[must_use]\nfn active_first",
                                        f"#[{attribute}(clippy::double_must_use)]\n#[must_use]\nfn active_first")
            cases.append((suppressed, POSITIVE[1:]))
        for level, directive in (("warning", "warn"), ("error", "deny")):
            oracle = []
            for source, positive in cases:
                text = source.replace("#![warn(", f"#![{directive}(")
                raw = driver(directory, text, NAMES)
                require("pinned Clippy sites and levels", expected(level, text, positive), locations(raw))
                oracle.append((text, raw))
            for profile in ("clippy", "nagz"):
                states = [(text, check(root, text, NAMES, raw, messages=True, **{profile: True}))
                          for text, raw in oracle]
                edits(root, states[0], states[1], states[0], states[2], states[0], **{profile: True})


if __name__ == "__main__":
    main()
