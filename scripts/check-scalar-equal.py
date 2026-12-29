"""Compare written scalar literal eq_op diagnostics with the pinned driver."""
from collections import Counter
import json
from pathlib import Path
import shutil
import subprocess
from tempfile import TemporaryDirectory

from live import reference_levels, scan

source = Path("corpus/typed/scalar_equal_operands.rs")
lint = "clippy::eq_op"
expected = Counter((line, 13, "error")
                   for line, text in enumerate(source.read_text().splitlines(), 1)
                   if text.endswith("// positive"))
driver = Counter((site.line, site.column, level)
                 for site, level in reference_levels(source, test=True) if site.lint == lint)
if expected.total() != 6 or driver != expected:
    raise ValueError(("pinned scalar equal operand controls changed", driver, expected))
project, report, _ = scan(source, test=True, deny_warnings=False)
def positions(report):
    return Counter((item["line"], item["column"], item["severity"])
                   for item in report["diagnostics"] if item["code"] == lint)


actual = positions(report)
if actual != expected:
    raise ValueError({"missing": expected - actual, "extra": actual - expected})
with TemporaryDirectory(dir="scratch") as directory:
    binary = Path(directory).resolve() / "whippy"
    shutil.copy2(Path("target/release/whippy").resolve(strict=True), binary)
    run = subprocess.run(
        [binary, project, "--message-format=json"], stdout=subprocess.PIPE, check=False,
    )
    if run.returncode not in (1, 3) or positions(json.loads(run.stdout)) != expected:
        raise ValueError(("scalar literal evidence unexpectedly requires the worker", run.returncode))
print("scalar equal operand controls matched with and without the worker", actual.total())
