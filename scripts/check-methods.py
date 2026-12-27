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

    # An external rule must work from the capture alone, even without scanner diagnostics.
    report.pop("diagnostics")
    consumer = "target/release/option-unwrap"
    expected = {"src/lib.rs": [fact for fact in files["src/lib.rs"]
                               if fact["answer"] in observations[1:]]}
    def consume():
        output = subprocess.run([consumer], input=json.dumps(report), text=True,
                                capture_output=True, check=True)
        return json.loads(output.stdout)

    if consume() != expected:
        raise ValueError("expected the Option call and unresolved evidence only")
    method_fact = observations[1]["definition"]["method"]
    method_fact["name"] = "unwrap_or_default"
    if consume() != {"src/lib.rs": expected["src/lib.rs"][1:]}:
        raise ValueError("another Option method must stay quiet")
    method_fact["name"] = "unwrap"
    method_fact["owner"]["origin"] = "local"
    if consume() != {"src/lib.rs": expected["src/lib.rs"][1:]}:
        raise ValueError("local lookalike with the same path must stay quiet")
    tree = subprocess.check_output(
        ["cargo", "tree", "--locked", "-p", "option-unwrap", "--edges", "normal",
         "--prefix", "none"], text=True)
    packages = {row.split()[0] for row in tree.splitlines()}
    if {name for name in packages if name.startswith(("whippy", "ra_ap_", "rustc_"))} != {"whippy-evidence"}:
        raise ValueError(tree)
    print("external rule normal dependencies", sorted(packages))
