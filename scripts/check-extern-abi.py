"""Compare omitted ABI declarations with rustc, clippy-driver and Whippy."""
from collections import Counter
import json
from pathlib import Path
import subprocess
import tempfile

from rule_controls import check, driver, edits, locations, package, require
from nagz_differential import Finding

SOURCE = Path("corpus/typed/missing_abi.rs")
LINT = "missing_abi"
NAMES = {LINT}


def expected(source, level):
    sites = Counter()
    for line_number, line in enumerate(source.splitlines(), 1):
        if "// expect" in line:
            sites[Finding(LINT, "main.rs", line_number, line.index("extern") + 1, level)] += 1
    return sites


def rustc(directory, source, edition):
    path = directory / "main.rs"
    path.write_text(source)
    with tempfile.TemporaryDirectory(dir="scratch") as output:
        run = subprocess.run(
            ["rustc", f"--edition={edition}", "--emit=metadata", "--error-format=json",
             "--out-dir", output, path],
            capture_output=True, text=True, timeout=180,
        )
    if run.returncode not in (0, 1):
        raise ValueError(run.stderr)
    observed = Counter()
    for raw in run.stderr.splitlines():
        message = json.loads(raw)
        if (message.get("code") or {}).get("code") != LINT:
            if message["level"] == "error" and not message["message"].startswith("aborting due to "):
                raise ValueError(message)
            continue
        span, = (entry for entry in message["spans"] if entry["is_primary"])
        observed[Finding(LINT, "main.rs", span["line_start"], span["column_start"],
                         message["level"])] += 1
    require("rustc status", int(any(site.level == "error" for site in observed)), run.returncode)
    return observed


def verify(directory, edition):
    directory.mkdir(parents=True)
    root = package(directory, edition=edition)
    source = SOURCE.read_text()
    warnings = expected(source, "warning")
    require("original count", 3, warnings.total())
    pinned_clippy = driver(directory, source, NAMES, edition=edition)
    require("clippy-driver original sites", warnings, locations(pinned_clippy))
    require("rustc original sites", warnings, rustc(directory, source, edition))

    for clippy_profile in (False, True):
        clean = check(root, source, NAMES, pinned_clippy, clippy=clippy_profile)
        denied = source.replace("#![warn(missing_abi)]", "#![deny(missing_abi)]")
        denied_expected = driver(directory, denied, NAMES, edition=edition)
        require("clippy-driver deny sites", expected(denied, "error"),
                locations(denied_expected))
        require("rustc deny sites", expected(denied, "error"),
                rustc(directory, denied, edition))
        check(root, denied, NAMES, denied_expected, clippy=clippy_profile)

        edited = source.replace("extern fn omitted_function() {} // expect",
                                "extern \"C\" fn omitted_function() {}")
        require("repaired count", 2, expected(edited, "warning").total())
        edited_expected = driver(directory, edited, NAMES, edition=edition)
        require("clippy-driver edited sites", expected(edited, "warning"),
                locations(edited_expected))
        require("rustc edited sites", expected(edited, "warning"),
                rustc(directory, edited, edition))
        changed = check(root, edited, NAMES, edited_expected, clippy=clippy_profile)
        edits(root, (source, clean), (edited, changed), clippy=clippy_profile)


with tempfile.TemporaryDirectory(dir="scratch") as folder:
    base = Path(folder).resolve()
    verify(base / "edition-2021", 2021)
    verify(base / "edition-2024", 2024)
print("missing ABI locations matched rustc, clippy-driver, and both Whippy profiles")
