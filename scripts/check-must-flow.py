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
        oracle = {}
        for level, options in (("warning", ()), ("error", ("-D", "clippy::double_must_use"))):
            want = expected(level)
            observed = driver(directory, SOURCE, NAMES, options=options)
            require("pinned Clippy sites and levels", want, locations(observed))
            oracle[level] = observed
        changed_payload = SOURCE.replace(", Signal> {", ", u8> {")
        changed_predicate = SOURCE.replace("cfg_attr(all(), must_use, deprecated)",
                                           "cfg_attr(any(), must_use, deprecated)")
        for profile in ("clippy", "nagz"):
            states = []
            for text, positive in ((SOURCE, POSITIVE),
                                   (changed_payload, POSITIVE[:-1]),
                                   (SOURCE, POSITIVE),
                                   (changed_predicate, ("active_first", "active_cfg_last", "imported_control_flow")),
                                   (SOURCE, POSITIVE)):
                raw = driver(directory, text, NAMES)
                require("pinned Clippy sites and levels", expected(source=text, positive=positive),
                        locations(raw))
                report = check(root, text, NAMES, raw, messages=True, **{profile: True})
                states.append((text, report))
            edits(root, states[0], states[1], clippy=profile == "clippy", nagz=profile == "nagz")
            edits(root, states[2], states[3], clippy=profile == "clippy", nagz=profile == "nagz")
            denied = SOURCE.replace("#![warn(clippy::double_must_use)]",
                                    "#![deny(clippy::double_must_use)]", 1)
            raw = driver(directory, denied, NAMES)
            require("pinned Clippy deny sites and levels", expected("error", denied), locations(raw))
            check(root, denied, NAMES, raw, messages=True, **{profile: True})


if __name__ == "__main__":
    main()
