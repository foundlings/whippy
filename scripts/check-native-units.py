"""Compare immutable crate and manifest callbacks against clean scans."""
from collections import Counter
from hashlib import sha256
import json
import os
from pathlib import Path
import subprocess
import sys
from tempfile import TemporaryDirectory

from edit_observations import response
from rule_controls import BINARY

TARGET = Path(os.environ.get("CARGO_TARGET_DIR", "target")).resolve()
LIB = TARGET / "debug" / ("libwhippy_fixture_units." + ("dylib" if sys.platform == "darwin" else "so"))
PREFIX = "fixture_units::"
APP = "nested/app/"
MANIFESTS = ["Cargo.toml", "lib/Cargo.toml", APP + "Cargo.toml"]
FILES = {
    MANIFESTS[0]: '[workspace]\nmembers=["lib","nested/app"]\nresolver="2"\n',
    MANIFESTS[1]: '[package]\nname="library"\nversion="0.1.0"\nedition="2021"\n[lib]\ntest=false\n[features]\ndefault=[]\nextra=[]\n',
    MANIFESTS[2]: '[package]\nname="application"\nversion="0.1.0"\nedition="2021"\n[dependencies]\nlibrary={path="../../lib"}\n[[bin]]\nname="application"\npath="src/main.rs"\ntest=false\n',
    "Cargo.lock": 'version=4\n[[package]]\nname="library"\nversion="0.1.0"\n[[package]]\nname="application"\nversion="0.1.0"\ndependencies=["library"]\n',
    "lib/src/lib.rs": "pub fn value() -> i32 { 1 }\n",
    APP + "build.rs": 'fn main() { std::fs::write("EXECUTED", "bad").unwrap(); panic!() }\n',
    APP + "src/main.rs": 'mod shared; fn main() {}\n',
    APP + "src/other.rs": 'mod shared; fn main() {}\n',
    APP + "src/bin/extra.rs": '#[path="../shared.rs"] mod shared; fn main() {}\n',
    APP + "src/shared.rs": "pub fn common() {}\n",
    ".cargo/config.toml": "[net]\noffline=true\n",
}


def exercise(folder):
    root = folder / "project"
    for name, data in FILES.items():
        path = root / name
        path.parent.mkdir(parents=True, exist_ok=True)
        path.write_text(data)
    manifest = folder / "plugins.json"
    metrics = folder / "metrics.jsonl"
    rules = [{"id": PREFIX + name, "level": "warn"} for name in ("crate_sources", "graph")]
    manifest.write_text(json.dumps({"libraries": [{
        "path": str(LIB), "sha256": sha256(LIB.read_bytes()).hexdigest(), "rules": rules}]}))
    args = [BINARY, root, "--message-format=json", "--plugin-manifest", manifest]
    env = dict(os.environ, WHIPPY_CACHE_DIR="")
    with subprocess.Popen([*args, "--serve"], stdin=subprocess.PIPE, stdout=subprocess.PIPE,
                          env=dict(env, WHIPPY_PLUGIN_METRICS=str(metrics))) as child:
        def scan(callbacks, main="main"):
            child.stdin.write(b"scan\n")
            child.stdin.flush()
            report = json.loads(response(child.stdout, 180))
            fresh = subprocess.run(args, capture_output=True, timeout=180, env=env)
            assert report == json.loads(fresh.stdout), report
            assert not (root / APP / "EXECUTED").exists() and not (root / "target").exists()
            if main == "invalid-lock":
                assert report["outcome"] == "failed" and [r["code"] for r in report["diagnostics"]] == ["metadata"]
                assert "--locked" in report["diagnostics"][0]["message"]
                return
            assert report["outcome"] != "failed", report["diagnostics"]
            counts = json.loads(metrics.read_text().splitlines()[-1])
            assert counts["callbacks"] == callbacks, (counts, callbacks, report.get("configuration_gaps"))
            gaps = [g for g in report["configuration_gaps"] if g["kind"] == "native_lint"]
            rows = [r for r in report["diagnostics"] if r["code"].startswith(PREFIX)]
            if main is None:
                assert gaps and not rows and report["outcome"] == "incomplete", report
                return
            assert not gaps, gaps
            expected = [(m, "manifest") for m in MANIFESTS] + [
                ("lib/src/lib.rs", "normal"), (APP + "build.rs", "normal"),
                (APP + f"src/{main}.rs", "normal"), (APP + "src/bin/extra.rs", "normal"),
                (APP + "src/bin/extra.rs", "test")]
            seen = Counter()
            for row in rows:
                facts = json.loads(row["message"])
                graph = facts["graph"]
                path, mode = graph["path"], graph["mode"]
                seen[path, mode] += 1
                assert graph["manifests"] == {m: (root / m).read_text() for m in MANIFESTS}
                assert graph["edges"] == [[MANIFESTS[2], MANIFESTS[1]]]
                assert row["primary_spans"][0]["path"] == path, row
                if mode == "manifest":
                    assert row["code"] == PREFIX + "graph" and "sources" not in facts
                else:
                    assert row["code"] == PREFIX + "crate_sources"
                    paths = [path]
                    if path.startswith(APP + "src/"):
                        paths.append(APP + "src/shared.rs")
                    assert facts["sources"] == {p: (root / p).read_text() for p in paths}
            assert seen == Counter(expected), seen
        try:
            scan(8)
            scan(0)
            for name, data, count, main in [
                ("lib/src/lib.rs", FILES["lib/src/lib.rs"].replace("1", "2"), 1, "main"),
                (MANIFESTS[1], FILES[MANIFESTS[1]] + "# member\n", 8, "main"),
                (MANIFESTS[2], FILES[MANIFESTS[2]].replace("main.rs", "other.rs"), 8, "other"),
                ("Cargo.lock", FILES["Cargo.lock"] + "# lock\n", 8, "main"),
                ("rust-toolchain.toml", Path("rust-toolchain.toml").read_text(), 8, "main"),
                (MANIFESTS[1], FILES[MANIFESTS[1]].replace("default=[]", 'default=["extra"]'), 8, "main"),
                (".cargo/config.toml", '[build]\nrustflags=["--cfg","unit_probe"]\n', 8, "main"),
                (".cargo/config.toml", FILES[".cargo/config.toml"] + "# config\n", 8, "main"),
                (MANIFESTS[0], FILES[MANIFESTS[0]].replace("nested/app", "*/app"), 0, None),
                ("Cargo.lock", "version=4\n", 0, "invalid-lock"),
            ]:
                print(name, count, main, flush=True)
                path = root / name
                path.write_text(data)
                scan(count, main)
                if name in FILES:
                    path.write_text(FILES[name])
                else:
                    path.unlink()
                scan(0)
        finally:
            child.stdin.close()
            child.wait(timeout=30)


with TemporaryDirectory(prefix="whippy-units-") as temporary:
    exercise(Path(temporary).resolve())
