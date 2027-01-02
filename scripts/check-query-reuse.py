"""Check dependency fan-out against clean Whippy reports and actual source visits."""
from itertools import combinations
import os
from pathlib import Path
import re
import subprocess
import tempfile

from edit_observations import batches, checked_report, require_questions, same_report
from edit_workspace import (PROVIDER_QUERIES, WRAPPED_QUERIES, question_rows,
                            PUBLIC_CALL, PUBLIC_RETURN, INDEPENDENT, PROVIDER, CUSTOM,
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
    if result.returncode != 1:
        raise ValueError(("unexpected scan status", result.returncode,
                          result.stdout.decode(), result.stderr.decode()))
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

    def check(label, normal, test, *, custom=False, branch_questions=PUBLIC_CALL,
              restored_normal=(), restored_test=()):
        key = (provider.read_text(), branch.read_text(), (root / "user1/Cargo.toml").read_text())
        required = {path: PUBLIC_CALL for path in consumers}
        required[origin] = WRAPPED_QUERIES if custom else PROVIDER_QUERIES
        if branch_questions:
            required[standalone] = branch_questions
        hits = {"normal": normal, "test": test}
        restored = {"normal": restored_normal, "test": restored_test}
        # The same written query can resolve differently in the two graphs.
        requests = {"normal": required, "test": {**required, harness: PUBLIC_CALL}}
        independent = branch_questions == PUBLIC_CALL
        count = 2 * len(required) + 1
        if key not in clean:
            reference, metrics, sources = visit(root, "", custom, independent)
            if sources != count or any(m["access"] != "disabled" for m in metrics.values()):
                raise ValueError((label, "reference", sources, metrics))
            clean[key] = reference
        actual, metrics, sources = visit(root, cache, custom, independent)
        same_report(clean[key], actual, label)
        require_questions(question_rows(actual), {**required, harness: PUBLIC_CALL})
        possible_hits = []
        for mode, files in requests.items():
            size = len(files)
            required_hits = sum(len(files[path]) for path in hits[mode])
            total = sum(map(len, files.values()))
            row = metrics[mode]
            reused = row["reused"]
            expected = "miss" if not reused else "hit" if reused == total else "partial"
            observed = (row["access"], row["packages"], row["queries"], row["questions"])
            packages = len({path.split("/", 1)[0] for path in files})
            if observed != (expected, packages, size, total):
                raise ValueError((label, mode, expected, packages, size, total, observed))
            # Restored content may still have a valid shard. Allow only whole
            # replies for named restored queries, and keep required hits exact.
            allowed = {
                len(hits[mode]) + len(paths)
                for length in range(len(restored[mode]) + 1)
                for paths in combinations(restored[mode], length)
                if required_hits + sum(len(files[path]) for path in paths) == reused
            }
            if not allowed:
                raise ValueError((label, mode, "unexpected reused count", reused, restored[mode]))
            possible_hits.append(allowed)
        if not any(sources == count - n - t for n in possible_hits[0] for t in possible_hits[1]):
            raise ValueError((label, "source lookups", sources, metrics))
        print(label, "reused", sum(m["reused"] for m in metrics.values()),
              "questions, source lookups", sources, flush=True)

    provider_chain = (*consumers, origin)
    all_normal = (*provider_chain, standalone)
    independent_test = (standalone, harness)
    all_test = (*provider_chain, *independent_test)
    check("cold", (), ())
    check("idle", all_normal, all_test)
    for phase in ("whitespace", "private_body", "public_signature", "revert"):
        provider.write_text(STATES[phase])
        check(phase, (standalone,), independent_test, custom=phase == "public_signature",
              restored_normal=provider_chain if phase == "revert" else (),
              restored_test=provider_chain if phase == "revert" else ())

    branch.write_text(original.replace(INDEPENDENT, ""))
    check("removed earlier query", provider_chain, provider_chain, branch_questions=())
    # The reduced request is a full normal hit. It must preserve the earlier reply.
    branch.write_text(original)
    check("restored byte-identical query", all_normal, provider_chain, restored_test=independent_test)
    branch.write_text(original.replace(INDEPENDENT, "pub fn read() -> u8 { 0 }\n"))
    check("literal return questions", provider_chain, provider_chain, branch_questions=PUBLIC_RETURN)
    branch.write_text(original)
    check("restored call questions", provider_chain, provider_chain, restored_normal=(standalone,), restored_test=independent_test)
    branch.write_text(original.replace("x: Option", "y: Option").replace("x.unwrap", "y.unwrap"))
    check("same-span edited binding", provider_chain, provider_chain)
    branch.write_text(original)
    check("restored earlier query", provider_chain, provider_chain, restored_normal=(standalone,), restored_test=independent_test)

    # Macro reachability reads across source roots, even outside Cargo edges.
    provider.write_text(PROVIDER + "macro_rules! helper { () => { 1 } }\n")
    check("added global macro input", (), ())
    provider.write_text(PROVIDER)
    check("removed global macro input", (), (), restored_normal=all_normal, restored_test=all_test)

    add_relay(root)
    check("added renamed edges", (), ())
    check("idle through relay", all_normal, all_test)
    provider.write_text(CUSTOM)
    check("direct and transitive signature", (standalone,), independent_test, custom=True)
    provider.write_text(PROVIDER)
    check("restored both consumers", (standalone,), independent_test, restored_normal=provider_chain, restored_test=provider_chain)
    entries = list(cache.glob("normal.*.answers"))
    if not entries:
        raise ValueError("no normal answer shards to damage")
    for entry in entries:
        entry.write_bytes(b"corrupt")
    check("damaged normal", (), all_test)
    check("repaired normal", all_normal, all_test)
    if (root / "target").exists():
        raise ValueError("unexpected build artifacts")


with tempfile.TemporaryDirectory(dir="scratch") as directory:
    verify(Path(directory).resolve())
