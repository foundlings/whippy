"""Compare Whippy to direct clippy-driver output for local controls."""
import json
from pathlib import Path

from live import reference, scan
from oracle import Site, compare

source = Path("corpus/control/main.rs")
expected = reference(source)
if Site("clippy::unwrap_used", "main.rs", 30, 17) not in expected:
    raise ValueError("missing live control")
folder, report, actual = scan(source)
names = {row["name"] for row in report["coverage"]}
if not names:
    raise ValueError("missing registry")
result = compare([site for site in expected if site.lint in names], actual, names)
(folder / "comparison.json").write_text(json.dumps({
    "lints": result, "expected": [vars(site) for site in expected],
    "actual": [vars(site) for site in actual], "coverage": report["coverage"],
}, indent=2) + "\n")
for lint, counts in result.items():
    if any(counts.values()):
        print(lint, counts)
for required in ("dropping_copy_types", "unsafe_code", "unreachable_patterns", "clippy::unwrap_used", "clippy::expect_used"):
    if result[required] != {"found": 1, "missed": 0, "false": 0}:
        raise ValueError(f"live regression for {required}: {result[required]}")
if result["unfulfilled_lint_expectations"] != {"found": 1, "missed": 1, "false": 0}:
    raise ValueError("expected only the short signature to be diagnosed")
