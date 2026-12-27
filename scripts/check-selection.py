"""Exercise automatic query selection with an isolated scanner and no sibling worker."""
import json
from pathlib import Path
import shutil
import subprocess
import tempfile

folder = Path(tempfile.mkdtemp(prefix="selection.", dir="scratch"))
print(folder, flush=True)
scanner = folder / "whippy"
shutil.copy2("target/release/whippy", scanner)
(folder / "Cargo.toml").write_text("""
[workspace]
[package]
name="selection"
version="0.1.0"
edition="2024"
[lints.clippy]
unwrap_used="deny"
""")
src = folder / "src"
src.mkdir()
root = src / "lib.rs"
root.write_text("")
subprocess.run(["cargo", "generate-lockfile", "--offline"], cwd=folder, check=True)
(src / "calls.rs").write_text("fn f(x: Option<u8>) { x.unwrap(); }")


def check(source, required):
    root.write_text(source)
    run = subprocess.run([scanner, folder, "--message-format=json"],
                         stdout=subprocess.PIPE, check=False)
    report = json.loads(run.stdout)
    if run.returncode != 3 or report["diagnostics"]:
        raise ValueError((source, report["diagnostics"]))
    gaps = report["configuration_gaps"]
    if ({"kind": "worker_missing"} in gaps) != required:
        raise ValueError((source, gaps))
    if "#[expect(" in source and {"kind": "unchecked_expectation",
                                "target": "clippy::unwrap_used"} not in gaps:
        raise ValueError("query planning consumed an expectation")


check("mod calls;", True)
check("#[expect(clippy::unwrap_used)] mod calls;", True)
check("#[allow(clippy::unwrap_used)] mod calls;", False)
check("#[cfg(any())] fn disabled(x: Option<u8>) { x.unwrap(); }", False)
check("fn quiet(x: Option<u8>) { x.expect(\"allowed\"); }", False)
check('#[allow(clippy::unwrap_used)] mod calls; #[path="calls.rs"] mod loud;', True)
