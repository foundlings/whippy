"""Compare map_err identity dispatch, exact evidence and served edits."""
from collections import Counter
from pathlib import Path
from tempfile import TemporaryDirectory

from edit_observations import compare_served
from nagz_differential import Finding, require
from rule_controls import BINARY, check, driver, locations, package

LINT = "clippy::map_identity"
SOURCE = Path("corpus/typed/map_err_identity.rs")
POSITIVE_COUNT = 2
QUIET_COUNT = 6


def marked(text, marker):
    return {
        line
        for line, source in enumerate(text.splitlines(), 1)
        if source.rstrip().endswith(f"// {marker}")
    }


def reference(directory, text, level):
    raw = driver(directory, text, {LINT})
    hits = marked(text, "hit")
    quiet = marked(text, "quiet")
    require("positive markers", POSITIVE_COUNT, len(hits))
    require("quiet controls", QUIET_COUNT, len(quiet))
    expected = Counter(
        Finding(LINT, "main.rs", line, text.splitlines()[line - 1].index(".map_err") + 1, level)
        for line in hits
    )
    require("exact original driver starts", expected, locations(raw))
    return raw


def at_level(text, level):
    return text.replace(
        "#![warn(clippy::map_identity)]",
        f"#![{level}(clippy::map_identity)]",
        1,
    )


def unanswered_fact(report, source):
    marker = "input.map_err(|error| error)"
    start = source.encode().index(marker.encode())
    span = {"start": start, "end": start + len(marker.encode())}
    facts = report.get("evidence", {}).get("main.rs", [])
    matches = [
        fact
        for fact in facts
        if fact.get("ask") == {"span": span, "want": {"iterator_map": "map_identity"}}
    ]
    if len(matches) != 1 or matches[0].get("answer") != {"unavailable": "unresolved"}:
        raise ValueError(("exact unresolved map_err identity fact", span, matches))


def main():
    source = SOURCE.read_text()
    edited = source.replace(
        "Ok(1).map_err(|error| error); // hit",
        "Ok(1); // quiet",
        1,
    )
    if edited == source:
        raise ValueError("missing served map_err identity edit")
    require("edited quiet marker count", QUIET_COUNT + 1, len(marked(edited, "quiet")))
    unresolved = (
        "#![allow(dead_code)]\n#![warn(clippy::map_identity)]\n"
        "fn unresolved(input: Missing) { let _ = input.map_err(|error| error); }\nfn main() {}"
    )
    with TemporaryDirectory(dir="scratch") as temporary:
        directory = Path(temporary).resolve()
        root = package(directory)
        driver_dir = directory / "driver"
        driver_dir.mkdir()
        for clippy in (False, True):
            for level in ("warn", "deny"):
                original = at_level(source, level)
                repaired = at_level(edited, level)
                severity = "warning" if level == "warn" else "error"
                expected = reference(driver_dir, original, severity)
                remaining = driver(driver_dir, repaired, {LINT})
                require("one standard identity after edit", Counter({site: n for site, n in locations(expected).items() if "std::convert::identity" in original.splitlines()[site.line - 1]}), locations(remaining))
                before = check(root, original, {LINT}, expected, clippy=clippy)
                after = check(root, repaired, {LINT}, remaining, clippy=clippy)
                compare_served(
                    BINARY,
                    root,
                    directory / f"cache-{clippy}-{level}",
                    root / "main.rs",
                    [(original, before), (repaired, after), (original, before)],
                    clippy=clippy,
                )
            report = check(root, unresolved, {LINT}, Counter(), clippy=clippy,
                           options=("--evidence",))
            unanswered_fact(report, unresolved)
    print("Two map_err identity starts, quiet controls, exact unanswered evidence and reversals matched.")


if __name__ == "__main__":
    main()
