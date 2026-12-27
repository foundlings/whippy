"""Say which definition chain makes a macro reach a target in the pinned snapshot."""
import json
from pathlib import Path
import subprocess
import sys

metadata = json.loads(Path("scratch/meta.json").read_text())
sysroot = subprocess.check_output(["rustc", "--print", "sysroot"], text=True).strip()
folders = {Path(package["manifest_path"]).parent for package in metadata["packages"]}
folders.add(Path(sysroot) / "lib/rustlib/src/rust/library")
files = {str(path) for folder in folders for path in folder.rglob("*.rs")
         if "target" not in path.relative_to(folder).parts}
print(len(files), "files", file=sys.stderr)
subprocess.run(["target/release/whippy-worker", "--reach=" + sys.argv[1], *sys.argv[2:]],
               input="\n".join(sorted(files)), text=True, check=True)
