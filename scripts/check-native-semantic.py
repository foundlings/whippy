"""Two loaded rules must see the same typed evidence for a method call."""
from hashlib import sha256
import json
import os
from pathlib import Path
import subprocess
import sys
from tempfile import TemporaryDirectory

from rule_controls import BINARY, package

TARGET = Path(os.environ.get("CARGO_TARGET_DIR", "target")).resolve()
LIB = {"darwin": "lib{}.dylib", "linux": "lib{}.so", "win32": "{}.dll"}[sys.platform]
RULES = ("fixture_semantic::first", "fixture_semantic::second")


def main():
    library = TARGET / "debug" / LIB.format("whippy_fixture_semantic")
    with TemporaryDirectory(dir="scratch") as directory:
        folder = Path(directory).resolve()
        root = package(folder)
        (root / "main.rs").write_text("fn main() { let value = 2_i32; value.abs(); }\n")
        manifest = folder / "plugins.json"
        manifest.write_text(json.dumps({"libraries": [{
            "path": str(library), "sha256": sha256(library.read_bytes()).hexdigest(),
            "rules": [{"id": name, "level": "warn"} for name in RULES],
        }]}))
        result = subprocess.run(
            [BINARY, root, "--message-format=json", "--plugin-manifest", manifest],
            env=dict(os.environ, WHIPPY_CACHE_DIR=""), timeout=180, capture_output=True, text=True)
        report = json.loads(result.stdout)
        assert result.returncode == 1 and report["outcome"] == "findings", (
            result.returncode, result.stderr, report["diagnostics"])
        assert report["scope"]["parsed_visits"] == 1
        rows = [row for row in report["diagnostics"] if row["code"] in RULES]
        assert sorted(row["code"] for row in rows) == list(RULES), report["diagnostics"]
        assert len({row["message"] for row in rows}) == 1, rows
        assert all(token in rows[0]["message"] for token in ('"i32"', '"abs"')), rows
        sentinels(folder, manifest)
        failures(folder, root, manifest)
        revisions(folder, manifest)


def revisions(folder, manifest):
    from edit_observations import response
    from edit_workspace import member
    root = folder / "workspace"
    root.mkdir()
    (root / "Cargo.toml").write_text('[workspace]\nresolver="3"\nmembers=["provider","user"]\n')
    provider = member(root, "provider", "")
    source = "#![deny(clippy::unwrap_used)]\npub fn read() { let _ = provider::get().unwrap(); }\n"
    member(root, "user", source, provider=True)
    (root / "Cargo.lock").write_text(
        'version = 4\n[[package]]\nname="provider"\nversion="0.1.0"\n'
        '[[package]]\nname="user"\nversion="0.1.0"\ndependencies=["provider"]\n')
    metrics = folder / "plugin.jsonl"
    env = dict(os.environ, WHIPPY_CACHE_DIR="", CARGO_NET_OFFLINE="true")
    base = [BINARY, root, "--message-format=json", "--evidence"]
    args = [*base, "--plugin-manifest", manifest]
    def clean(command):
        from edit_observations import batches
        proc = subprocess.run(command, capture_output=True, env=dict(env, WHIPPY_METRICS="1"), timeout=180)
        assert proc.returncode in (0, 1), (proc.returncode, proc.stderr[:300], proc.stdout[:500])
        report = json.loads(proc.stdout)
        total = sum(len(rows) for rows in report["evidence"].values())
        for batch in batches(proc.stderr.decode()).values():
            assert batch["questions"] == total, (batch, total)
        return report
    with subprocess.Popen([*args, "--serve"], stdin=subprocess.PIPE, stdout=subprocess.PIPE,
                          env=dict(env, WHIPPY_PLUGIN_METRICS=str(metrics))) as child:
        try:
            for width, parses, plans, scans in [(8, 2, 4, 4), (8, 0, 0, 0), (16, 1, 2, 4), (8, 1, 0, 0)]:
                provider.write_text(f"pub fn get() -> Option<u{width}> {{ Some(1) }}\n")
                child.stdin.write(b"scan\n")
                child.stdin.flush()
                report = json.loads(response(child.stdout, 180))
                counts = json.loads(metrics.read_text().splitlines()[-1])
                assert counts["syntax_parses"] == parses, (width, counts)
                assert counts.get("planning_callbacks") == plans, (width, counts, plans)
                assert counts["callbacks"] == scans, (width, counts, scans)
                assert any(d["code"] == "clippy::unwrap_used" for d in report["diagnostics"])
                reference = clean(args)
                assert report == reference, [k for k in report if report[k] != reference.get(k)]
                builtin = clean(base)
                assert report["evidence"] == builtin["evidence"], report["evidence"]["user/src/lib.rs"]
                facts = report["evidence"]["user/src/lib.rs"]
                for kind, text in [("type", "provider::get()"), ("definition", "provider::get().unwrap()")]:
                    start = source.index(text)
                    key = {"span": {"start": start, "end": start + len(text)}, "want": kind}
                    assert sum(f["ask"] == key for f in facts) == 1, (key, facts)
                rows = [d for d in report["diagnostics"] if d["code"] in RULES]
                assert sorted(d["code"] for d in rows) == list(RULES), report["diagnostics"]
                assert all(f'"u{width}"' in d["message"] for d in rows), rows
                print(width, counts, "questions per mode", sum(map(len, report["evidence"].values())), flush=True)
        finally:
            child.stdin.close()
            child.wait(timeout=180)
    assert not (root / "target").exists()


def failures(folder, root, manifest):
    from edit_observations import response
    source = root / "main.rs"
    metrics = folder / "failure.jsonl"
    args = [BINARY, root, "--message-format=json", "--plugin-manifest", manifest, "--serve"]
    env = dict(os.environ, WHIPPY_CACHE_DIR="", WHIPPY_PLUGIN_METRICS=str(metrics))
    cases = [
        ("fn main() { let value = 2_i32; value.abs(); return; }", "cancelled"),
        ("fn main() { opaque!(); }", "Unsupported"),
        ("fn main() { let value = 2_i32; value.unresolved(); }", "unavailable"),
    ]
    with subprocess.Popen(args, stdin=subprocess.PIPE, stdout=subprocess.PIPE, env=env) as child:
        try:
            for text, reason in cases:
                source.write_text(text)
                for _ in range(2):
                    child.stdin.write(b"scan\n")
                    child.stdin.flush()
                    report = json.loads(response(child.stdout, 180))
                    gaps = [g for g in report["configuration_gaps"] if g["kind"] == "native_lint"]
                    assert report["outcome"] == "incomplete", (reason, report["outcome"], gaps)
                    assert len(gaps) == 1 and reason in gaps[0]["message"], (reason, gaps)
                    assert not any(d["code"] in RULES for d in report["diagnostics"])
                    assert json.loads(metrics.read_text().splitlines()[-1])["callbacks"] == 0
        finally:
            child.stdin.close()
            child.wait(timeout=180)


def sentinels(folder, manifest):
    root = folder / "sentinels"
    macro = root / "probe"
    macro.mkdir(parents=True)
    (root / "Cargo.toml").write_text(
        '[workspace]\nmembers=["probe"]\n[package]\nname="consumer"\nversion="0.1.0"\n'
        'edition="2024"\n[lib]\npath="lib.rs"\ntest=false\n[dependencies]\nprobe={path="probe"}\n')
    (macro / "Cargo.toml").write_text(
        '[package]\nname="probe"\nversion="0.1.0"\nedition="2024"\n'
        '[lib]\npath="lib.rs"\nproc-macro=true\ntest=false\n')
    (root / "Cargo.lock").write_text(
        'version = 4\n[[package]]\nname="consumer"\nversion="0.1.0"\ndependencies=["probe"]\n'
        '[[package]]\nname="probe"\nversion="0.1.0"\n')
    (root / "build.rs").write_text(
        'fn main() -> std::io::Result<()> { std::fs::write(env!("BUILD_MARKER"), "ran") }\n')
    (macro / "lib.rs").write_text(
        'use proc_macro::TokenStream;\n#[proc_macro_derive(Probe)]\n'
        'pub fn probe(_: TokenStream) -> TokenStream {\n'
        '    std::fs::write(env!("MACRO_MARKER"), "ran").expect("write marker");\n'
        '    TokenStream::new()\n}\n')
    (root / "lib.rs").write_text(
        '#[derive(probe::Probe)]\npub struct Unit;\n'
        'pub fn read(value: i32) -> i32 { value.abs() }\n')
    build, expansion = folder / "build-ran", folder / "macro-ran"
    result = subprocess.run([BINARY, root, "--message-format=json", "--plugin-manifest", manifest],
                            env=dict(os.environ, BUILD_MARKER=str(build), MACRO_MARKER=str(expansion),
                                     WHIPPY_CACHE_DIR="", CARGO_NET_OFFLINE="true"),
                            capture_output=True, timeout=180)
    assert not any(path.exists() for path in [build, expansion, root / "target"])
    report = json.loads(result.stdout)
    rows = [d for d in report["diagnostics"] if d["code"] in RULES]
    assert sorted(d["code"] for d in rows) == list(RULES), (report["diagnostics"], report.get("configuration_gaps"))


if __name__ == "__main__":
    main()
