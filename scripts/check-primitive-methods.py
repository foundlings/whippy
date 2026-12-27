"""Check configured primitive method identities against live Clippy."""
from collections import Counter
import json
from pathlib import Path
import shutil
import subprocess
import tempfile

from live import reference_levels

source = Path("corpus/primitive-methods/main.rs")
lint = "clippy::disallowed_methods"
expected = Counter((site.line, site.column, level)
                   for site, level in reference_levels(source) if site.lint == lint)
pinned = Counter([(7, 18, "warning"), (8, 13, "warning"), (9, 22, "warning"),
                  (11, 10, "warning"), (12, 19, "warning"), (14, 18, "error")])
if expected != pinned:
    raise ValueError(("Clippy controls changed", expected))

root = Path(tempfile.mkdtemp(dir="scratch", prefix="primitive-methods."))
(root / "src").mkdir()
shutil.copyfile(source, root / "src/main.rs")
shutil.copyfile(source.with_name("clippy.toml"), root / "clippy.toml")
(root / "Cargo.toml").write_text(
    '[workspace]\n[package]\nname="primitive_methods"\nversion="0.1.0"\nedition="2024"\n')
subprocess.run(["cargo", "generate-lockfile", "--offline"], cwd=root, check=True)
run = subprocess.run(["target/release/whippy", root, "--message-format=json"],
                     stdout=subprocess.PIPE, check=False)
(root / "report.json").write_bytes(run.stdout)
diagnostics = [d for d in json.loads(run.stdout)["diagnostics"] if d["code"] == lint]
actual = Counter((d["line"], d["column"], d["severity"]) for d in diagnostics)
print(root, "primitive methods", (expected & actual).total(), "matched", flush=True)
if actual != expected:
    raise ValueError({"missed": expected - actual, "extra": actual - expected})
if run.returncode != 1 or any(d["path"] != "src/main.rs" for d in diagnostics):
    raise ValueError((run.returncode, diagnostics))
for d in diagnostics:
    if ("use project bounds" in d["message"]) != (d["line"] in (7, 8, 9)):
        raise ValueError(("wrong configured reason", d))
