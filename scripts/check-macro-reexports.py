"""Compare configured standard macro exports and their defining paths."""
from collections import Counter
import json
from pathlib import Path
import shutil
import subprocess
import tempfile

from live import reference_levels

source = Path("corpus/macro-reexports/main.rs")
lint = "clippy::disallowed_macros"
expected = Counter((site.line, site.column, level) for site, level in reference_levels(source)
                   if site.lint == lint)
pinned = Counter((line, 13, "error") for line in range(5, 12))
pinned[21, 13, "error"] += 1
if expected != pinned:
    raise ValueError(("Clippy controls changed", expected))
root = Path(tempfile.mkdtemp(dir="scratch", prefix="macro-exports."))
(root / "src").mkdir()
shutil.copyfile(source, root / "src/main.rs")
shutil.copyfile(source.with_name("clippy.toml"), root / "clippy.toml")
(root / "Cargo.toml").write_text(
    '[workspace]\n[package]\nname="exports"\nversion="0.1.0"\nedition="2024"\n')
subprocess.run(["cargo", "generate-lockfile", "--offline"], cwd=root, check=True)
for flags in (["--evidence"], []):
    run = subprocess.run(["target/release/whippy", root, "--message-format=json", *flags],
                         stdout=subprocess.PIPE, check=False)
    report = json.loads(run.stdout)
    (root / ("evidence.json" if flags else "report.json")).write_bytes(run.stdout)
    actual = Counter((d["line"], d["column"], d["severity"])
                     for d in report["diagnostics"] if d["code"] == lint)
    print(root, flags, "macro exports", (expected & actual).total(), "matched", flush=True)
    if flags:
        paths = Counter(site["definition"]["macro"]["path"]
                        for fact in report["evidence"]["src/main.rs"]
                        for site in fact["answer"].get("expansion", {}).get("sites", [])
                        if site["written"] == "caller" and "macro" in site["definition"])
        if paths["alloc::macros::vec"] != 4 or paths["core::macros::builtin::cfg"] != 3:
            raise ValueError(("lost original identities", paths))
    if actual != expected or run.returncode != 1:
        raise ValueError({"missed": expected - actual, "extra": actual - expected})
