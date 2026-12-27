"""Compare exact enum cast primary locations and severity with live Clippy."""
from collections import Counter
import json
from pathlib import Path
import subprocess
import tempfile

from live import scan

source = Path("corpus/typed/enum_casts.rs")
certain = "clippy::cast_enum_truncation"
possible = "clippy::cast_possible_truncation"
lints = {certain, possible}

with tempfile.TemporaryDirectory(dir="scratch") as output:
    run = subprocess.run(
        ["clippy-driver", "--edition=2024", "--emit=metadata", "--check-cfg=cfg()",
         "--error-format=json", "--out-dir", output, source],
        capture_output=True, text=True, check=False,
    )
expected = Counter()
for line in run.stderr.splitlines():
    diagnostic = json.loads(line)
    code = (diagnostic.get("code") or {}).get("code")
    if code not in lints:
        if diagnostic["level"] == "error" and not diagnostic["message"].startswith("aborting due to "):
            raise ValueError(f"unexpected Clippy error: {diagnostic['message']}")
        continue
    primary = [span for span in diagnostic["spans"] if span["is_primary"]]
    if len(primary) != 1 or Path(primary[0]["file_name"]).resolve() != source.resolve():
        raise ValueError(f"invalid Clippy primary locations: {primary}")
    span = primary[0]
    expected[code, span["line_start"], span["column_start"], diagnostic["level"]] += 1

known = Counter([
    (possible, 12, 17, "warning"), (certain, 13, 17, "warning"),
    (possible, 27, 13, "warning"), (certain, 28, 13, "warning"),
    (possible, 41, 13, "warning"), (certain, 42, 13, "warning"),
    (possible, 55, 13, "error"), (certain, 62, 13, "error"),
])
if run.returncode != 1 or expected != known:
    raise ValueError(f"unexpected Clippy controls: {expected}")

_, report, _ = scan(source, deny_warnings=False)
actual = Counter((d["code"], d["line"], d["column"], d["severity"])
                 for d in report["diagnostics"] if d["code"] in lints)
print("enum casts and severity", (expected & actual).total(), "matched",
      (expected - actual).total(), "missed", (actual - expected).total(), "extra")
if actual != expected:
    raise ValueError({"missed": expected - actual, "extra": actual - expected})
