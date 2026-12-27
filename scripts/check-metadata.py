"""Distinguish metadata cache materialization from compiling the inspected package."""
import json
import os
from pathlib import Path
import subprocess
import tempfile
import time

scanner = Path("target/release/whippy").resolve()
root = Path(tempfile.mkdtemp(prefix="metadata.", dir="scratch")).resolve()
print(root, flush=True)
(root / "src").mkdir()
(root / "src/lib.rs").write_text('compile_error!("source was built");\npub fn f(x:Option<u8>){ x.unwrap(); }')
(root / "build.rs").write_text('compile_error!("build script was built");')
(root / "Cargo.toml").write_text("""[workspace]
[package]
name="metadata-control"
version="0.1.0"
edition="2024"
[dependencies]
axum="=0.8.9"
rayon="=1.12.0"
""")
subprocess.run(["cargo", "generate-lockfile", "--offline"], cwd=root, check=True)
common = ["cargo", "metadata", "--format-version=1", "--offline", "--locked"]
host = subprocess.check_output(["rustc", "--print", "host-tuple"], text=True).strip()
for name, command in [
    ("declared", [*common, "--no-deps"]),
    ("resolved", [*common, "--filter-platform", host]),
    ("scanner", [scanner, root, "--evidence", "--message-format=json"]),
]:
    dest = root / name
    start = time.time_ns()
    run = subprocess.run(command, cwd=root, stdout=subprocess.PIPE,
                         env=dict(os.environ, CARGO_NET_OFFLINE="true", CARGO_TARGET_DIR=str(dest)))
    data = json.loads(run.stdout)
    if name == "scanner":
        owners = [fact["answer"].get("definition", {}).get("method", {}).get("owner", {})
                  for fact in data["evidence"]["src/lib.rs"]]
        if run.returncode != 3 or not any(o.get("path") == "option::Option" for o in owners):
            raise ValueError(data)
    elif run.returncode or not any(p["name"] == "metadata-control" for p in data["packages"]):
        raise ValueError("missing metadata control")
    libraries = list(dest.rglob("*.rlib"))
    local = [path for path in dest.rglob("*") if "metadata-control" in path.name or "metadata_control" in path.name]
    if local:
        raise ValueError(local)
    print(name, "rlibs", len(libraries), "predating command",
          sum(p.stat().st_mtime_ns < start for p in libraries), "local artifacts", len(local), flush=True)
