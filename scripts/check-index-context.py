"""Check both indexing exemptions on independent test targets and configuration edits."""
from collections import Counter
from itertools import product
import json
import os
from pathlib import Path
import subprocess
import tempfile

from edit_observations import compare_served
from nagz_differential import Finding, parse_whippy, require
from rule_controls import BINARY, driver, locations, package

INDEX = "clippy::indexing_slicing"
SLICE = "clippy::string_slice"
BOUNDS = "clippy::out_of_bounds_indexing"
NAMES = {INDEX, SLICE, BOUNDS}
PATHS = ("context.rs", "tests/conventional.rs")


def expected(path, tests, constants):
    sites = [Finding(SLICE, path, 8, 14, "warning"), Finding(BOUNDS, path, 21, 13, "error")]
    if not constants:
        sites.append(Finding(BOUNDS, path, 15, 5, "error"))
    if not tests or not path.startswith("tests/"):
        sites.extend(Finding(INDEX, path, line, col, "warning") for line, col in [(6, 13), (7, 14)])
        if not constants:
            sites.extend(Finding(INDEX, path, line, col, "warning")
                         for line, col in [(4, 19), (9, 21), (12, 5)])
    if not tests:
        sites.extend([Finding(INDEX, path, 19, 13, "warning"),
                      Finding(INDEX, path, 20, 14, "warning"),
                      Finding(INDEX, path, 27, 9, "error")])
    return Counter(sites)


def verify(directory):
    oracle = directory / "oracle"
    root = package(directory)
    for folder in [oracle, root]:
        (folder / "tests").mkdir(parents=True)
    text = Path("corpus/index-context/main.rs").read_text()
    manifest = root / "Cargo.toml"
    manifest.write_text(manifest.read_text().split("[[bin]]")[0] + "autotests=false\n" + "".join(
        f'[[test]]\nname="{Path(path).stem}"\npath="{path}"\n' for path in PATHS))
    for path in PATHS:
        (root / path).write_text(text)
    config = root / "clippy.toml"
    reports = []
    problems = []
    for tests, constants in product((False, True), repeat=2):
        settings = (f"allow-indexing-slicing-in-tests = {str(tests).lower()}\n"
                    f"suppress-restriction-lint-in-const = {str(constants).lower()}\n")
        (oracle / "clippy.toml").write_text(settings)
        pinned = Counter()
        for path in PATHS:
            sites = locations(driver(oracle, text, NAMES, test_target=path))
            require("driver " + path, expected(path, tests, constants), sites)
            pinned.update(sites)
        config.write_text(settings)
        result = subprocess.run(
            [BINARY, root, "--message-format=json"], capture_output=True, timeout=180,
            env=dict(os.environ, WHIPPY_CACHE_DIR="", CARGO_NET_OFFLINE="true"))
        actual = parse_whippy(result.returncode, result.stdout)
        observed = Counter({site: n for site, n in actual.items() if site.lint in NAMES})
        if observed != pinned:
            problems.append((settings, "missing", pinned - observed, "extra", observed - pinned))
        report = json.loads(result.stdout)
        if any(key in json.dumps(report["configuration_gaps"])
               for key in ("allow-indexing-slicing-in-tests", "suppress-restriction-lint-in-const")):
            problems.append((settings, report["configuration_gaps"]))
        reports.append((settings, report))
        print("test exemption", tests, "const exemption", constants, "expected", pinned.total(),
              "matched", (pinned & observed).total(), "extra", (observed - pinned).total(), flush=True)
    if problems:
        raise ValueError(problems)
    compare_served(BINARY, root, directory / "cache", config, reports + reports[:1])
    if (root / "target").exists():
        raise ValueError("unexpected build output")
    print("served configuration edits and reversal matched")


with tempfile.TemporaryDirectory(dir="scratch") as directory:
    verify(Path(directory).resolve())
