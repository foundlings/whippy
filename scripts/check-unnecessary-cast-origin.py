"""Check primitive import aliases, user aliases and served cast reversals."""
import json
import os
from collections import Counter
from pathlib import Path
import subprocess

from edit_observations import compare_served
from live import reference, scan

BINARY = Path("target/release/whippy").resolve()
SOURCE = Path("corpus/typed/unnecessary_cast_source.rs")
LINT = "clippy::unnecessary_cast"
EXPECTED = Counter([(21, 5), (24, 5)])

driver = Counter((site.line, site.column) for site in reference(SOURCE) if site.lint == LINT)
if driver != EXPECTED:
    raise ValueError(("unexpected original Clippy sites", driver, EXPECTED))

root, clean, sites = scan(SOURCE)
actual = Counter((site.line, site.column) for site in sites if site.lint == LINT)
if actual != EXPECTED:
    raise ValueError(("unnecessary cast sites", actual, EXPECTED))

source = root / SOURCE.name
original = source.read_text()
edited = original.replace("renamed_value as u32", "renamed_value as u64")
if edited == original:
    raise ValueError("served edit marker was not found")


def clean_report(text):
    source.write_text(text)
    run = subprocess.run([BINARY, root, "--message-format=json"], capture_output=True,
                         timeout=180, env=dict(os.environ, WHIPPY_CACHE_DIR=""))
    report = json.loads(run.stdout)
    expected_status = {"clean": 0, "findings": 1, "incomplete": 3}[report["outcome"]]
    if run.returncode != expected_status:
        raise ValueError(("unexpected clean scan status", run.returncode, report["outcome"]))
    return report


edited_report = clean_report(edited)
reversed_report = clean_report(original)
if clean != reversed_report:
    raise ValueError("clean scan did not return to its original report")
compare_served(BINARY, root, root / "served-cache", source,
               [(original, clean), (edited, edited_report), (original, clean)])
print("two original driver sites, alias exclusion and served reversal matched")
