"""Compare standard collection `as_ptr` casts with pinned Clippy in both profiles."""
from collections import Counter
import json
from pathlib import Path
import tempfile

from rule_controls import Finding, check, driver, edits, locations, package, require

source = Path("corpus/typed/as_ptr_cast_mut.rs")
lint = "clippy::as_ptr_cast_mut"
names = {lint, "unfulfilled_lint_expectations"}
indexed = {
    "ui/as_ptr_cast_mut.rs": [20, 13],
    "ui/as_ptr_cast_mut_unfixable.rs": [13, 22],
}
records = [
    json.loads(line)
    for line in Path("corpus/clippy/references.jsonl").read_text().splitlines()
]
for name, location in indexed.items():
    record = next(item for item in records if item["output"] == name.removesuffix(".rs") + ".stderr")
    if record["state"] != "indexed" or record["sources"].get(name) != [[lint, *location]]:
        raise ValueError((name, location, record))

sites = ((20, 13), (21, 22), (24, 13), (27, 13), (35, 13), (53, 13))
with tempfile.TemporaryDirectory(dir="scratch") as directory:
    folder = Path(directory).resolve()
    root = package(folder)
    original = source.read_text()
    changed = original.replace(
        "let _ = string.as_ptr() as *mut u8;",
        "let _ = string.as_ptr() as *const u8;",
        1,
    )
    for level in ("warn", "deny"):
        text = original.replace("#![warn(", f"#![{level}(")
        expected = driver(folder, text, names)
        require("pinned cast positions", Counter(
            Finding(lint, "main.rs", line, column,
                    "error" if level == "deny" or line == 53 else "warning")
            for line, column in sites
        ), locations(expected))
        for clippy in (False, True):
            check(root, text, names, expected, clippy=clippy)

    for clippy in (False, True):
        states = []
        for text in (original, changed, original):
            expected = driver(folder, text, names)
            report = check(root, text, names, expected, clippy=clippy)
            states.append((text, report))
        edits(root, *states, clippy=clippy)

print("Standard as_ptr cast starts, levels and served reversals matched.")
