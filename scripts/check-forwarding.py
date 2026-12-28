"""Compare direct forwarding closure locations and severity with live Clippy."""
from collections import Counter
from pathlib import Path
import json
import subprocess
import tempfile

from live import reference_levels, scan
from oracle import Site

source = Path("corpus/typed/forwarding.rs")
lint = "clippy::redundant_closure"
expected = Counter((site, level) for site, level in reference_levels(source) if site.lint == lint)
known = Counter((Site(lint, source.name, line, column), level) for line, column, level in [
    (20, 23, "warning"), (21, 25, "warning"), (22, 20, "warning"), (23, 27, "warning"),
    (24, 25, "warning"), (24, 50, "warning"), (48, 25, "error"),
    (64, 25, "warning"), (66, 25, "warning"),
])
if expected != known:
    raise ValueError(f"unexpected Clippy forwarding controls: {expected}")
_, report, _ = scan(source, deny_warnings=False)
actual = Counter((Site(lint, d["path"], d["line"], d["column"]), d["severity"])
                 for d in report["diagnostics"] if d["code"] == lint)
print("forwarding closures and severity", (expected & actual).total(), "matched",
      (expected - actual).total(), "missed", (actual - expected).total(), "extra")
if actual != expected:
    raise ValueError({"missed": expected - actual, "extra": actual - expected})

# Check repeated borrows and consuming wrappers separately. A safe function can
# also be coerced to an unsafe pointer, which cannot replace a safe closure.
state = Path("corpus/typed/forwarding_state.rs")
_, report, _ = scan(state, deny_warnings=False)
driver = Counter((s.line, s.column, level) for s, level in reference_levels(state) if s.lint == lint)
found = Counter((d["line"], d["column"], d["severity"])
                for d in report["diagnostics"] if d["code"] == lint)
borrowed = Counter([(5, 20, "warning"), (8, 25, "warning"), (14, 25, "warning"),
                    (22, 21, "error"), (23, 21, "error"), (25, 21, "error")])
excluded = Counter([(37, 24, "warning"), (38, 25, "warning"), (41, 25, "warning")])
if driver != borrowed + excluded:
    raise ValueError(driver)
if found != borrowed:
    raise ValueError({"missed": borrowed - found, "extra": found - borrowed})
print("callable boundaries", found.total(), "matched",
      excluded.total(), "custom or moving wrappers excluded")

generic = Path("corpus/typed/forwarding_generic.rs")
driver = Counter((s.line, s.column, level) for s, level in reference_levels(generic)
                 if s.lint == lint)
# A consuming FnOnce cannot be forwarded through a borrow.
if driver.pop((19, 17, "warning"), 0) != 1:
    raise ValueError("unexpected consuming callback reference")
if driver != Counter([(4, 39, "warning"), (9, 39, "warning"),
                      (14, 17, "error"), (15, 21, "error")]):
    raise ValueError(driver)
_, report, _ = scan(generic, deny_warnings=False)
found = Counter((d["line"], d["column"], d["severity"])
                for d in report["diagnostics"] if d["code"] == lint)
if found != driver:
    raise ValueError({"missed": driver - found, "extra": found - driver})
print("borrowed generic callbacks", found.total(), "matched")

nullary = Path("corpus/typed/forwarding_nullary.rs")
driver = Counter((s.line, s.column, level) for s, level in reference_levels(nullary)
                 if s.lint == lint)
borrowed = Counter([(9, 12, "warning"), (10, 10, "warning"),
                    (15, 20, "error"), (18, 11, "warning")])
excluded = Counter((line, column, "warning")
                   for line, column in [(22, 10), (23, 11), (24, 28), (26, 10)])
if driver != borrowed + excluded:
    raise ValueError(driver)
_, report, _ = scan(nullary, deny_warnings=False)
found = Counter((d["line"], d["column"], d["severity"])
                for d in report["diagnostics"] if d["code"] == lint)
if found != borrowed:
    raise ValueError({"missed": borrowed - found, "extra": found - borrowed})
print("borrowed nullary callbacks", found.total(), "matched", excluded.total(), "excluded")

reduce_source = Path("corpus/typed/forwarding_reduce.rs")
driver = Counter((s.line, s.column, level) for s, level in reference_levels(reduce_source)
                 if s.lint == lint)
reductions = Counter([(4, 30, "warning"), (8, 27, "error"), (9, 27, "error")])
# Clippy also recognizes this custom consumer. Whippy requires Iterator identity.
if driver != reductions + Counter([(18, 26, "warning")]):
    raise ValueError(driver)
_, report, _ = scan(reduce_source, deny_warnings=False)
actual = Counter((d["line"], d["column"], d["severity"])
                 for d in report["diagnostics"] if d["code"] == lint)
if actual != reductions:
    raise ValueError({"missed": reductions - actual, "extra": actual - reductions})
print("binary reductions", actual.total(), "matched, custom consumer excluded")

vectors = Path("corpus/typed/forwarding_vec.rs")
codes = {lint, "unfulfilled_lint_expectations"}
driver = Counter((s.lint, s.line, s.column, level)
                 for s, level in reference_levels(vectors) if s.lint in codes)
# The driver recognizes the unqualified spelling, including comments, and
# leaves the renamed and qualified forms quiet even with deny enabled.
if driver != Counter([(lint, 5, 40, "warning"), (lint, 18, 40, "error"),
                      (lint, 19, 40, "error")]):
    raise ValueError(driver)
_, report, _ = scan(vectors, deny_warnings=False)
observed = Counter((d["code"], d["line"], d["column"], d["severity"])
                   for d in report["diagnostics"] if d["code"] in codes)
if observed != driver:
    raise ValueError({"missed": driver - observed, "extra": observed - driver})
if {"kind": "unchecked_expectation", "target": lint} in report["configuration_gaps"]:
    raise ValueError("expected vector closure was not recognized")
print("empty vector closures", observed.total(), "matched, expectation fulfilled")

fallbacks = Path("corpus/typed/forwarding_static.rs")
driver = Counter((s.line, s.column, level) for s, level in reference_levels(fallbacks)
                 if s.lint == lint)
static = Counter([(7, 27, "warning"), (12, 27, "error")])
# The driver also warns on a shorter receiver lifetime and a custom consumer.
if driver != static + Counter([(15, 27, "warning"), (29, 19, "warning")]):
    raise ValueError(driver)
# Compile only this synthetic reference, independently of Whippy.
with tempfile.TemporaryDirectory(dir="scratch") as directory:
    for lines, errors in [({7, 12}, set()), ({8, 15, 18}, {(8, "E0597"), (15, "E0521"), (18, "E0597")})]:
        source_lines = fallbacks.read_text().splitlines()
        for line in lines:
            source_lines[line - 1] = source_lines[line - 1].replace("|| text()", "text").replace("|| byte()", "byte")
        rewritten = Path(directory) / "rewrite.rs"
        rewritten.write_text("\n".join(source_lines))
        run = subprocess.run(["rustc", "--edition=2024", "--error-format=json", "--emit=metadata",
                              "--out-dir", directory, rewritten], stderr=subprocess.PIPE, check=False)
        actual_errors = {(span["line_start"], message["code"]["code"])
                         for raw in run.stderr.splitlines()
                         if (message := json.loads(raw)).get("code") and message["level"] == "error"
                         for span in message["spans"] if span["is_primary"]}
        if run.returncode != int(bool(errors)) or actual_errors != errors:
            raise ValueError((run.returncode, actual_errors, errors))
_, report, _ = scan(fallbacks, deny_warnings=False)
observed = Counter((d["line"], d["column"], d["severity"])
                   for d in report["diagnostics"] if d["code"] == lint)
if observed != static:
    raise ValueError({"missed": static - observed, "extra": observed - static})
print("static fallback closures", observed.total(), "matched, shorter and custom excluded")

borrowed_items = Path("corpus/typed/forwarding_borrowed.rs")
driver = Counter((s.line, s.column, level) for s, level in reference_levels(borrowed_items)
                 if s.lint == lint)
items = Counter([(18, 10, "warning"), (29, 12, "error")])
if driver != items + Counter([(20, 10, "warning")]):
    raise ValueError(driver)
# These synthetic programs prove why the custom Deref suggestion is excluded.
with tempfile.TemporaryDirectory(dir="scratch") as directory:
    original = borrowed_items.read_text()
    direct = original.replace("read(|| label());", "read(label);", 1).replace(
        "number(|| value());", "number(value);")
    eager = direct.replace("read(|| nested());", "read(**nested);")
    for program, count in [(original, 2), (direct, 2), (eager, 1)]:
        rewritten = Path(directory) / "callback.rs"
        rewritten.write_text(program)
        binary = Path(directory) / "callback"
        subprocess.run(["rustc", "--edition=2024", rewritten, "-o", binary], check=True)
        output = subprocess.check_output([binary])
        if output != b"dereferenced\n" * count:
            raise ValueError((count, output))
_, report, _ = scan(borrowed_items, deny_warnings=False)
observed = Counter((d["line"], d["column"], d["severity"])
                   for d in report["diagnostics"] if d["code"] == lint)
if observed != items:
    raise ValueError({"missed": items - observed, "extra": observed - items})
print("borrowed function items", observed.total(), "matched, custom Deref changes evaluation count")

immediate = Path("corpus/typed/forwarding_immediate.rs")
driver = Counter((s.line, s.column, level) for s, level in reference_levels(immediate)
                 if s.lint == lint)
if driver != Counter([(8, 13, "warning"), (9, 34, "warning"), (18, 10, "error")]):
    raise ValueError(driver)
_, report, _ = scan(immediate, deny_warnings=False)
observed = Counter((d["line"], d["column"], d["severity"])
                   for d in report["diagnostics"] if d["code"] == lint)
if observed != driver:
    raise ValueError({"missed": driver - observed, "extra": observed - driver})
print("immediate forwarding closures", observed.total(), "matched")

shared = Path("corpus/typed/forwarding_shared.rs")
driver = Counter((s.line, s.column, level) for s, level in reference_levels(shared)
                 if s.lint == lint)
independent = Counter([(12, 21, "warning"), (22, 25, "error")])
# Static, mutable and returned borrows need separate lifetime reasoning.
excluded = Counter((line, column, "warning") for line, column in [(16, 28), (17, 32), (18, 28)])
if driver != independent + excluded:
    raise ValueError(driver)
_, report, _ = scan(shared, deny_warnings=False)
observed = Counter((d["line"], d["column"], d["severity"])
                   for d in report["diagnostics"] if d["code"] == lint)
if observed != independent:
    raise ValueError({"missed": independent - observed, "extra": observed - independent})
print("independent shared inputs", observed.total(), "matched", excluded.total(), "excluded")
