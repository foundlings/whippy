"""Compare redundant iterator argument locations and severity with live Clippy."""
import json
import subprocess
import tempfile
from collections import Counter
from pathlib import Path

from live import reference_levels, scan
from oracle import Site

source = Path("corpus/typed/iterator_arguments.rs")
lint = "clippy::useless_conversion"
expected = Counter((site, level) for site, level in reference_levels(source) if site.lint == lint)
known = Counter((Site(lint, source.name, line, column), level) for line, column, level in [
    (17, 12, "warning"), (18, 12, "warning"), (19, 11, "warning"), (21, 17, "warning"),
    (24, 12, "warning"), (27, 13, "warning"), (49, 12, "error"),
    (67, 12, "warning"), (76, 16, "warning"), (79, 16, "warning"),
    (82, 16, "warning"), (85, 16, "warning"), (89, 16, "error"),
])
if expected != known:
    raise ValueError(f"unexpected Clippy iterator argument controls: {expected}")
_, report, _ = scan(source, deny_warnings=False)
actual = Counter((Site(lint, d["path"], d["line"], d["column"]), d["severity"])
                 for d in report["diagnostics"] if d["code"] == lint)
print("iterator arguments and severity", (expected & actual).total(), "matched",
      (expected - actual).total(), "missed", (actual - expected).total(), "extra")
if actual != expected:
    raise ValueError({"missed": expected - actual, "extra": actual - expected})

# Check removal against the reference driver on this standalone control only.

obligations = Path("corpus/typed/iterator_obligations.rs")
driver = Counter((site.line, site.column, level)
                 for site, level in reference_levels(obligations) if site.lint == lint)
valid = Counter([(18, 22, "warning"), (22, 13, "error")])
if driver != valid + Counter([(26, 13, "warning"), (27, 25, "warning"), (36, 23, "warning")]):
    raise ValueError(driver)
lines = obligations.read_text().splitlines()
with tempfile.TemporaryDirectory(dir="scratch") as directory:
    for line, errors in [(18, []), (22, []), (25, ["E0277"]), (26, ["E0308"]), (27, ["E0308"]), (36, ["E0308"])]:
        if lines[line - 1].count(".into_iter()") != 1:
            raise ValueError(f"missing conversion at {line}")
        edited = lines.copy()
        edited[line - 1] = edited[line - 1].replace(".into_iter()", "")
        result = subprocess.run(
            ["clippy-driver", "--edition=2024", "--emit=metadata", "--cap-lints=allow",
             "--error-format=json", "--out-dir", directory, "-"],
            input="\n".join(edited), text=True, stderr=subprocess.PIPE, check=False)
        diagnostics = [json.loads(row) for row in result.stderr.splitlines()]
        codes = [d["code"]["code"] for d in diagnostics if d["level"] == "error" and d["code"]]
        if codes != errors or result.returncode != int(bool(errors)):
            raise ValueError((line, result.stderr[:600]))
        print("removal", line, codes or "accepted")
_, report, _ = scan(obligations, deny_warnings=False)
found = Counter((d["line"], d["column"], d["severity"])
                for d in report["diagnostics"] if d["code"] == lint)
if found != valid:
    raise ValueError({"missed": valid - found, "extra": found - valid})
print("verified iterator substitutions", found.total(), "valid removals")
