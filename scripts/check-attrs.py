"""Pin lint and test attribute diagnostics against the bundled Clippy driver."""
from collections import Counter
from pathlib import Path
import tempfile

from live import reference_levels
from nagz_differential import Finding, require
from rule_controls import check, driver, edits, locations, package

SOURCE = Path("corpus/attrs/main.rs")
SITES = [
    ("allow_attributes_without_reason", 4, 1, "warning"),
    ("allow_attributes", 8, 3, "warning"),
    ("allow_attributes_without_reason", 8, 1, "warning"),
    ("allow_attributes", 11, 3, "warning"),
    ("allow_attributes_without_reason", 20, 1, "warning"),
    ("allow_attributes", 31, 7, "error"),
    ("allow_attributes_without_reason", 31, 5, "warning"),
    ("ignore_without_reason", 36, 1, "warning"),
    ("should_panic_without_expect", 44, 1, "warning"),
    ("inline_always", 62, 1, "warning"),
    ("inline_fn_without_body", 72, 5, "error"),
    ("repr_packed_without_abi", 80, 1, "warning"),
    ("deprecated_semver", 86, 14, "error"),
]
TEST_LINES = {36, 44}
NAMES = {"clippy::" + name for name, _, _, _ in SITES}


def expected(sites):
    return Counter(Finding("clippy::" + lint, "main.rs", line, col, level)
                   for lint, line, col, level in sites)


def observations(path):
    return Counter((Finding(site.lint, site.path, site.line, site.column, level), "")
                   for site, level in reference_levels(path, test=True) if site.lint in NAMES)


def main():
    text = SOURCE.read_text()
    changed = text.replace('#[ignore]\nfn pending', '#[ignore = "explicit reason"]\nfn pending')
    changed = changed.replace('since = "later"', 'since = "2.4.1"')
    with tempfile.TemporaryDirectory(dir="scratch") as directory:
        directory = Path(directory)
        root = package(directory)
        normal = driver(directory, text, NAMES)
        require("normal driver", expected(s for s in SITES if s[1] not in TEST_LINES),
                locations(normal))
        check(root, text, NAMES, normal)
        manifest = root / "Cargo.toml"
        manifest.write_text(manifest.read_text().replace("test=false", "test=true"))
        full = observations(SOURCE)
        require("test driver", expected(SITES), locations(full))
        original = check(root, text, NAMES, full)
        check(root, text, NAMES, full, clippy=True)
        # Each edit repairs one independent diagnostic.
        reduced = Counter({(site, message): count
                           for (site, message), count in full.items()
                           if site.line not in {36, 86}})
        require("changed normal driver", expected(s for s in SITES
                                                  if s[1] not in TEST_LINES | {86}),
                locations(driver(directory, changed, NAMES)))
        edited = check(root, changed, NAMES, reduced)
        edits(root, (text, original), (changed, edited))
        print(f"{full.total()} matched attribute sites and {reduced.total()} after edit")


if __name__ == "__main__":
    main()
