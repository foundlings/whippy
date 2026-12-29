"""Compare equal and ordered integer clamp bounds across both profiles."""
from collections import Counter
import json
from pathlib import Path
import subprocess

from live import reference_levels, scan

source = Path("corpus/typed/equal_clamp.rs")
lint = "clippy::manual_clamp"
lines = source.read_text().splitlines()
ordered = Counter((line, 5, "warning") for line, text in enumerate(lines, 1)
                  if text.endswith("// ordered"))
equal = Counter((line, 5, "warning") for line, text in enumerate(lines, 1)
                if text.endswith("// equal"))
reference = Counter((site.line, site.column, severity)
                    for site, severity in reference_levels(source) if site.lint == lint)
expected = ordered + equal
if ordered.total() != 1 or equal.total() != 3 or reference != expected:
    raise ValueError(("unexpected pinned controls", reference, expected))


def positions(report):
    return Counter((item["line"], item["column"], item["severity"])
                   for item in report["diagnostics"] if item["code"] == lint)


folder, native, _ = scan(source, deny_warnings=False)
if positions(native) != ordered:
    raise ValueError(("native clamp diagnostics changed", positions(native), ordered))
run = subprocess.run(
    ["target/release/whippy", folder, "--compat=clippy", "--message-format=json"],
    stdout=subprocess.PIPE, check=False,
)
compatible = json.loads(run.stdout)
status = int(any(item.get("severity") != "warning" for item in compatible["diagnostics"]))
if run.returncode != status:
    raise ValueError(("unexpected compatibility exit status", run.returncode, compatible))
actual = positions(compatible)
if actual != expected:
    raise ValueError({"missing": expected - actual, "extra": actual - expected})
print("equal integer clamp controls matched in both profiles")
