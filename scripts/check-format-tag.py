"""Check source-defined formatting wrappers against the pinned Clippy driver."""
from collections import Counter
from pathlib import Path
import json
import os
import subprocess
import tempfile

from rule_controls import Finding, check, edits, locations, package, require

LINT = "clippy::format_in_format_args"
NAMES = {LINT}
SOURCE = Path("corpus/typed/fmt_tag.rs").read_text()


def original_driver(folder, text, level):
    source = folder / "main.rs"
    source.write_text(text.replace("#![warn(clippy::format_in_format_args)]", f"#![{level}(clippy::format_in_format_args)]"))
    process = subprocess.run(
        ["clippy-driver", "--edition=2024", "--emit=metadata", "--error-format=json",
         "--out-dir", folder, source], capture_output=True, timeout=180,
        env=dict(os.environ, CLIPPY_CONF_DIR=str(folder)))
    findings = Counter()
    for line in process.stderr.splitlines():
        message = json.loads(line)
        code = message.get("code")
        if code is None or code["code"] != LINT:
            if message.get("level") == "error" and not message.get("message", "").startswith("aborting due to "):
                raise ValueError(message)
            continue
        primary, = (span for span in message["spans"] if span["is_primary"])
        if Path(primary["file_name"]) != source:
            primary = primary.get("expansion", {}).get("span", primary)
        if Path(primary["file_name"]) != source:
            raise ValueError(primary)
        site = Finding(LINT, "main.rs", primary["line_start"], primary["column_start"], message["level"])
        findings[(site, message["message"])] += 1
    if process.returncode != int(any(site.level == "error" for site, _ in findings)):
        raise ValueError(("driver status", process.returncode))
    return findings


with tempfile.TemporaryDirectory(dir="scratch") as directory:
    folder = Path(directory).resolve()
    root = package(folder)
    for level in ("warn", "deny"):
        pinned = original_driver(folder, SOURCE, level)
        expected = Counter({LINT: 5})
        actual = Counter()
        for (site, _), count in pinned.items():
            actual[site.lint] += count
        require(f"pinned {level} wrapper controls", expected, actual)
        for profile in (False, True):
            report = check(root, SOURCE, NAMES, pinned, clippy=profile)
            clean_source = SOURCE.replace('format!("failed at {}", 1)', 'format_args!("failed at {}", 1)')
            clean_driver = original_driver(folder, clean_source, level)
            clean = check(root, clean_source, NAMES, clean_driver, clippy=profile)
            edits(root, (SOURCE, report), (clean_source, clean), clippy=profile)
            quiet = original_driver(folder, clean_source, level)
            require(f"clean {level} wrapper controls", Counter(), quiet)
    print("format wrapper counters, profile levels and served reversal matched")
