"""Check dependency fan-out against clean Whippy reports and actual source visits."""
import json
import os
from pathlib import Path
import re
import subprocess
import tempfile

from edit_observations import batches, checked_report, require_questions, same_report
from edit_workspace import (PUBLIC_CALL, PUBLIC_RETURN, INDEPENDENT, PROVIDER, CUSTOM,
                            STATES, generate, member)


def add_relay(root):
    # One consumer now has a transitive path to the same upstream input. Both
    # edges are renamed. Keep the source spelling and diagnostic anchors fixed.
    manifest = root / "Cargo.toml"
    manifest.write_text(manifest.read_text().replace('"user*"', '"user*", "relay"'))
    member(root, "relay", "pub use upstream::get;\n")
    with (root / "relay/Cargo.toml").open("a") as file:
        file.write('\n[dependencies]\nupstream = { package="provider", path="../provider" }\n')
    user = root / "user1/Cargo.toml"
    user.write_text(user.read_text().replace('path = "../provider"', 'package="relay", path="../relay"'))
    subprocess.run(["cargo", "generate-lockfile", "--offline"], cwd=root, check=True, timeout=120)


def visit(root, store, custom, independent):
    result = subprocess.run(["target/release/whippy", root, "--message-format=json", "--evidence"],
                            env=dict(os.environ, WHIPPY_CACHE_DIR=str(store), WHIPPY_METRICS="1",
                                     WHIPPY_TRACE="1", CARGO_NET_OFFLINE="true"),
                            capture_output=True, timeout=180)
    report = checked_report(result.stdout, status=result.returncode, consumers=2, custom=custom,
                            independent_unwrap=independent)
    log = result.stderr.decode()
    sources = re.findall(r"^trace Source: (\d+) in ", log, flags=re.MULTILINE)
    return report, batches(log), int(sources[-1]) if sources else 0


def verify(directory):
    root = directory / "workspace"
    cache = directory / "cache"
    provider = generate(root, 2, 0)
    branch = root / "independent/src/lib.rs"
    original = branch.read_text()
    clean = {}

    standalone = "independent/src/lib.rs"
    harness = "independent/src/checks.rs"
    origin = "provider/src/lib.rs"
    consumers = ("user0/src/lib.rs", "user1/src/lib.rs")

    def check(label, normal, test, *, custom=False, branch_questions=PUBLIC_CALL):
        key = (provider.read_text(), branch.read_text(), (root / "user1/Cargo.toml").read_text())
        required = {path: PUBLIC_CALL for path in consumers}
        required[origin] = PUBLIC_RETURN * (2 if custom else 1)
        if branch_questions:
            required[standalone] = branch_questions
        hits = {"normal": normal, "test": test}
        requests = {"normal": required, "test": {harness: PUBLIC_CALL}}
        independent = branch_questions == PUBLIC_CALL
        count = len(required) + 1
        if key not in clean:
            reference, metrics, sources = visit(root, "", custom, independent)
            if sources != count or any(m["access"] != "disabled" for m in metrics.values()):
                raise ValueError((label, "reference", sources, metrics))
            clean[key] = reference
        actual, metrics, sources = visit(root, cache, custom, independent)
        same_report(clean[key], actual, label)
        require_questions(json.loads(actual)["evidence"], {**required, harness: PUBLIC_CALL})
        for mode, files in requests.items():
            size = len(files)
            reused = sum(len(files[path]) for path in hits[mode])
            total = sum(map(len, files.values()))
            expected = "miss" if not reused else "hit" if reused == total else "partial"
            row = metrics[mode]
            observed = (row["access"], row["packages"], row["queries"], row["questions"],
                        row["reused"])
            if observed != (expected, size, size, total, reused):
                raise ValueError((label, mode, expected, size, total, reused, observed))
        if sources != count - len(normal) - len(test):
            raise ValueError((label, "source lookups", sources, metrics))
        print(label, "reused", sum(m["reused"] for m in metrics.values()),
              "questions, source lookups", sources, flush=True)

    provider_chain = (*consumers, origin)
    all_normal = (*provider_chain, standalone)
    test = (harness,)
    check("cold", (), ())
    check("idle", all_normal, test)
    for phase in ("whitespace", "private_body", "public_signature", "revert"):
        provider.write_text(STATES[phase])
        check(phase, (standalone,), test, custom=phase == "public_signature")

    branch.write_text(original.replace(INDEPENDENT, ""))
    check("removed earlier query", provider_chain, (), branch_questions=())
    # The reduced request is a full normal hit. It must preserve the earlier reply.
    branch.write_text(original)
    check("restored byte-identical query", all_normal, ())
    branch.write_text(original.replace(INDEPENDENT, "pub fn read() -> u8 { 0 }\n"))
    check("only documentation questions", provider_chain, (), branch_questions=PUBLIC_RETURN)
    branch.write_text(original)
    check("restored call questions", provider_chain, ())
    branch.write_text(original.replace("x: Option", "y: Option").replace("x.unwrap", "y.unwrap"))
    check("same-span edited binding", provider_chain, ())
    branch.write_text(original)
    check("restored earlier query", provider_chain, ())

    # Macro reachability reads across source roots, even outside Cargo edges.
    provider.write_text(PROVIDER + "macro_rules! helper { () => { 1 } }\n")
    check("added global macro input", (), ())
    provider.write_text(PROVIDER)
    check("removed global macro input", (), ())

    add_relay(root)
    check("added renamed edges", (), ())
    check("idle through relay", all_normal, test)
    provider.write_text(CUSTOM)
    check("direct and transitive signature", (standalone,), test, custom=True)
    provider.write_text(PROVIDER)
    check("restored both consumers", (standalone,), test)
    (cache / "normal.answers").write_bytes(b"corrupt")
    check("damaged normal", (), test)
    check("repaired normal", all_normal, test)
    if (root / "target").exists():
        raise ValueError("unexpected build artifacts")


with tempfile.TemporaryDirectory(dir="scratch") as directory:
    verify(Path(directory).resolve())
