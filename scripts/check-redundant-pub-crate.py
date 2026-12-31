"""Check redundant pub(crate) visibility against Rust 1.100 and served edits."""
from collections import Counter
from pathlib import Path
import tempfile

from rule_controls import Finding, check, driver, edits, locations, package, require

LINT = "clippy::redundant_pub_crate"
SOURCE_PATH = Path("corpus/typed/redundant_pub_crate.rs")
SOURCE = SOURCE_PATH.read_text()
REEXPORT = "pub use toggled_source::surfaced as toggled_surface;"


def expected(source: str, *, level="warning", include_toggle=False):
    findings = Counter()
    for number, line in enumerate(source.splitlines(), 1):
        if "// lint" not in line and not (include_toggle and "// toggle" in line):
            continue
        column = line.index("pub(crate)") + 1
        item_kind = "import" if " use " in line else "module" if " mod " in line else "function"
        message = f"pub(crate) {item_kind} inside private module"
        findings[(Finding(LINT, "main.rs", number, column, level), message)] += 1
    return findings


def main() -> None:
    require("positive marker count", 18, SOURCE.count("// lint"))
    require("reexport toggle count", 1, SOURCE.count("// toggle"))
    with tempfile.TemporaryDirectory(dir="scratch") as directory:
        folder = Path(directory).resolve()
        root = package(folder)
        original = driver(folder, SOURCE, {LINT})
        wanted = expected(SOURCE)
        require("warning raw findings and messages", wanted, original)
        report = check(root, SOURCE, {LINT}, original, messages=True)

        changed = SOURCE.replace(f"{REEXPORT}\n", "")
        changed_findings = driver(folder, changed, {LINT})
        changed_wanted = expected(changed, include_toggle=True)
        require("removed reexport exposes one additional site", changed_wanted, changed_findings)

        denied = SOURCE.replace("#![warn(clippy::redundant_pub_crate)]",
                                "#![deny(clippy::redundant_pub_crate)]")
        denied_findings = driver(folder, denied, {LINT})
        require("deny raw findings and messages", expected(denied, level="error"), denied_findings)
        denied_report = check(root, denied, {LINT}, denied_findings, messages=True)

        for clippy in (False, True):
            changed_report = check(root, changed, {LINT}, changed_findings, messages=True,
                                   clippy=clippy)
            clean_report = check(root, SOURCE, {LINT}, original, messages=True, clippy=clippy)
            edits(root, (SOURCE, clean_report), (changed, changed_report),
                  (SOURCE, clean_report), clippy=clippy)
            check(root, denied, {LINT}, denied_findings, messages=True, clippy=clippy)

        print("Redundant pub(crate) controls, reexport edit and reversal checked")


if __name__ == "__main__":
    main()
