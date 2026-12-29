"""Compare compact and per-target diagnostics against separate Clippy modes."""

from collections import Counter
import json
import os
from pathlib import Path
import subprocess
import tempfile

from edit_observations import compare_served
from rule_controls import BINARY, driver, locations, package, require

LINT = "clippy::needless_return"
SOURCE = """#![allow(dead_code)]
#![warn(clippy::needless_return)]
fn shared() -> usize {
    return 1;
}
#[cfg(test)]
fn test_only() -> usize {
    return 2;
}
fn main() {}
"""


def positions(report):
    return Counter((row["mode"], row["line"], row["column"], row["severity"])
                   for row in report["diagnostics"] if row["code"] == LINT)


def scan(root, cache, *options, status=0):
    result = subprocess.run([BINARY, root, "--compat=clippy", "--message-format=json", *options],
                            capture_output=True, timeout=180,
                            env=dict(os.environ, CARGO_NET_OFFLINE="true", WHIPPY_CACHE_DIR=str(cache)))
    require("Whippy exit status", status, result.returncode)
    return json.loads(result.stdout)


with tempfile.TemporaryDirectory(dir="scratch") as directory:
    folder = Path(directory).resolve()
    root = package(folder)
    manifest = root / "Cargo.toml"
    manifest.write_text(manifest.read_text().replace("test=false", "test=true"))
    (root / "main.rs").write_text(SOURCE)
    expected = Counter()
    for mode, target in (("normal", None), ("test", "main.rs")):
        for site, count in locations(driver(folder, SOURCE, [LINT], test_target=target)).items():
            expected[mode, site.line, site.column, site.level] += count
    require("Clippy modes and lines", Counter({("normal", 4): 1, ("test", 4): 1, ("test", 8): 1}),
            Counter((mode, line) for mode, line, _, _ in expected.elements()))
    cache = folder / "cache"
    compact = scan(root, cache)
    require("compact primary locations",
            Counter({site: n for site, n in expected.items() if site[:2] != ("test", 4)}),
            positions(compact))
    options = ("--diagnostic-occurrences=target",)
    cold = scan(root, folder / "target-cache", *options)
    require("all target-mode occurrences", expected, positions(cold))
    if scan(root, folder / "target-cache", *options) != cold:
        raise ValueError("warm report differed from cold scan")
    edited = SOURCE.replace("    return 1;", "    1")
    source = root / "main.rs"
    source.write_text(edited)
    clean = scan(root, folder / "clean-cache", *options)
    require("edited report", Counter({site: n for site, n in expected.items() if site[1] == 8}),
            positions(clean))
    compare_served(BINARY, root, folder / "served-cache", source,
                   [(SOURCE, cold), (edited, clean), (SOURCE, cold)], clippy=True, options=options)
    escalated = SOURCE.replace("fn shared()", "#[cfg_attr(test, deny(clippy::needless_return))]\nfn shared()")
    source.write_text(escalated)
    expected_escalation = Counter()
    for mode, target in (("normal", None), ("test", "main.rs")):
        for site, count in locations(driver(folder, escalated, [LINT], test_target=target)).items():
            expected_escalation[mode, site.line, site.column, site.level] += count
    require("mode-specific severity",
            Counter({("normal", 5, "warning"): 1, ("test", 5, "error"): 1, ("test", 9, "warning"): 1}),
            Counter((mode, line, level) for mode, line, _, level in expected_escalation.elements()))
    require("mode-specific severity with target occurrences", expected_escalation,
            positions(scan(root, cache, *options, status=1)))
    if (root / "target").exists():
        raise ValueError("unexpected inspected build output")
    print("Compact, exact target modes, cold, warm and served edit reversal agree.")
