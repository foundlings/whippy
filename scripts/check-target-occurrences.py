"""Compare compact and per-target diagnostics against separate Clippy modes."""

from collections import Counter
import json
import os
from pathlib import Path
import subprocess
import tempfile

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


def scan(root, cache, *options):
    result = subprocess.run([BINARY, root, "--compat=clippy", "--message-format=json", *options],
                            capture_output=True, timeout=180,
                            env=dict(os.environ, CARGO_NET_OFFLINE="true", WHIPPY_CACHE_DIR=str(cache)))
    require("Whippy warning exit status", 0, result.returncode)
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
    require("all target-mode occurrences", expected,
            positions(scan(root, cache, "--diagnostic-occurrences=target")))
