"""Compare standard collection `as_ptr` casts with pinned Clippy in both profiles."""
from collections import Counter
import json
from pathlib import Path
import tempfile

from profile_controls import compare_profiles
from rule_controls import check, driver, edits, package

source = Path("corpus/typed/as_ptr_cast_mut.rs")
lint = "clippy::as_ptr_cast_mut"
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

known = Counter((lint, line, 13, level) for line, level in [
    (20, "warning"),
    (21, "warning"),
    (24, "warning"),
    (27, "warning"),
    (35, "warning"),
    (53, "error"),
])
compare_profiles(source, (lint,), Counter(), known)

with tempfile.TemporaryDirectory(dir="scratch") as directory:
    folder = Path(directory).resolve()
    root = package(folder)
    original = source.read_text()
    changed = original.replace(
        "let _ = string.as_ptr() as *mut u8;",
        "let _ = string.as_ptr() as *const u8;",
        1,
    )
    states = []
    for text in (original, changed, original):
        expected = driver(root, text, {lint})
        report = check(root, text, {lint}, expected, clippy=True)
        states.append((text, report))
    edits(root, *states, clippy=True)
