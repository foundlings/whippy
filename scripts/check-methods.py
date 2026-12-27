"""Exercise the release CLI and its sibling worker on a noncompiling crate."""
import json
import os
from pathlib import Path
import subprocess
import tempfile

def definitions(facts):
    return [fact["answer"] for fact in facts if fact["ask"]["want"] == "definition"]


def method(name, origin, owner):
    return {"definition": {"method": {
        "name": name, "owner": {"kind": "inherent", "origin": origin, "path": owner}}}}


os.environ["CARGO_NET_OFFLINE"] = "true"
with tempfile.TemporaryDirectory(dir="scratch") as folder:
    root = Path(folder)
    (root / "src").mkdir()
    (root / "Cargo.toml").write_text(
        "[workspace]\n[package]\nname='methods'\nversion='0.1.0'\nedition='2024'\n")
    (root / "build.rs").write_text('compile_error!("never execute");')
    (root / "src/lib.rs").write_text(
        "struct Mine; impl Mine { fn unwrap(self) {} }\n"
        "pub fn f(x:Option<u8>) { Mine.unwrap(); x.unwrap(); x.unknown(); }\n")
    subprocess.run(["cargo", "generate-lockfile", "--offline"], cwd=root, check=True)
    result = subprocess.run(["target/release/whippy", root, "--evidence",
                             "--message-format=json"], stdout=subprocess.PIPE, check=False)
    report = json.loads(result.stdout)
    if result.returncode != 3 or report["outcome"] != "incomplete":
        raise ValueError(report["diagnostics"])
    files = report["evidence"]
    # The build script is asked only about the macro it invokes.
    if sorted(files) != ["build.rs", "src/lib.rs"]:
        raise ValueError(f"expected the library and its build script: {sorted(files)}")
    observations = definitions(files["src/lib.rs"])
    if observations != [method("unwrap", "local", "Mine"),
                        method("unwrap", "builtin", "option::Option"),
                        {"unavailable": "unresolved"}]:
        raise ValueError(observations)
    if (root / "target/debug/build").exists():
        raise ValueError("unexpected build output")
    print(observations)
