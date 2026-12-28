"""Check dependency fan-out against clean Whippy reports and actual source visits."""
import os
from pathlib import Path
import re
import subprocess
import tempfile

from edit_observations import batches, checked_report, same_report
from edit_workspace import CALL_QUESTIONS, INDEPENDENT, PROVIDER, CUSTOM, STATES, generate, member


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

    def check(label, normal, test, *, custom=False, independent=True):
        key = (provider.read_text(), branch.read_text(), (root / "user1/Cargo.toml").read_text())
        sizes = (3 if independent else 2, 1)
        if key not in clean:
            reference, metrics, sources = visit(root, "", custom, independent)
            if sources != sum(sizes) or any(m["access"] != "disabled" for m in metrics.values()):
                raise ValueError((label, "reference", sources, metrics))
            clean[key] = reference
        actual, metrics, sources = visit(root, cache, custom, independent)
        same_report(clean[key], actual, label)
        for mode, size, reused in zip(("normal", "test"), sizes, (normal, test)):
            row = metrics[mode]
            expected = "miss" if not reused else "hit" if reused == size else "partial"
            observed = (row["access"], row["packages"], row["queries"], row["questions"],
                        row["reused"])
            if observed != (expected, size, size, size * CALL_QUESTIONS, reused * CALL_QUESTIONS):
                raise ValueError((label, mode, expected, size, reused, observed))
        if sources != sum(sizes) - normal - test:
            raise ValueError((label, "source lookups", sources, metrics))
        print(label, "reused", CALL_QUESTIONS * (normal + test), "questions, source lookups", sources, flush=True)

    check("cold", 0, 0)
    check("idle", 3, 1)
    for phase in ("whitespace", "private_body", "public_signature", "revert"):
        provider.write_text(STATES[phase])
        check(phase, 1, 1, custom=phase == "public_signature")

    branch.write_text(original.replace(INDEPENDENT, "pub fn read() -> u8 { 0 }\n"))
    check("removed earlier query", 2, 0, independent=False)
    # The reduced request was a full normal hit. Its file still contains the
    # prior record, so an exact restoration can reuse all three normal replies.
    branch.write_text(original)
    check("restored byte-identical query", 3, 0)
    branch.write_text(original.replace("x: Option", "y: Option").replace("x.unwrap", "y.unwrap"))
    check("same-span edited binding", 2, 0)
    branch.write_text(original)
    check("restored earlier query", 2, 0)

    # Macro reachability reads across source roots, even outside Cargo edges.
    provider.write_text(PROVIDER + "macro_rules! helper { () => { 1 } }\n")
    check("added global macro input", 0, 0)
    provider.write_text(PROVIDER)
    check("removed global macro input", 0, 0)

    add_relay(root)
    check("added renamed edges", 0, 0)
    check("idle through relay", 3, 1)
    provider.write_text(CUSTOM)
    check("direct and transitive signature", 1, 1, custom=True)
    provider.write_text(PROVIDER)
    check("restored both consumers", 1, 1)
    (cache / "normal.answers").write_bytes(b"corrupt")
    check("damaged normal", 0, 1)
    check("repaired normal", 3, 1)
    if (root / "target").exists():
        raise ValueError("unexpected build artifacts")


with tempfile.TemporaryDirectory(dir="scratch") as directory:
    verify(Path(directory).resolve())
