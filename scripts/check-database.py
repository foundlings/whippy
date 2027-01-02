"""Prove retained database identity independently of the disk response cache."""
from contextlib import contextmanager
import json
import os
from pathlib import Path
import signal
import subprocess
import tempfile

from edit_observations import batches, response, same_report, require_questions
from edit_workspace import PUBLIC_CALL, PUBLIC_RETURN, CUSTOM, PROVIDER, USER, generate, require_disk_census
from benchmark import canonical_json

BINARY = Path("target/release/whippy").resolve()
PREFIX = "whippy.snapshot.v1 "
TIMEOUT = 180
PUBLIC = PROVIDER + "pub fn other() -> u8 { 81 }\n"
MACRO = ("pub struct Wrapped; impl Wrapped { pub fn unwrap(self) -> u8 { 11 } }\n"
         "macro_rules! make { () => { Option<u8> } }\n"
         "pub fn get() -> make!() { loop {} }\n")
CONDITIONAL = ('#[cfg(not(feature="alternate"))]\n' +
               'pub fn get() -> Option<u8> { Some(1) }\n' +
               CUSTOM.replace("pub fn get()", '#[cfg(feature="alternate")]\npub fn get()'))


def reference(root):
    run = subprocess.run([BINARY, root, "--evidence", "--message-format=json"],
                         env=dict(os.environ, WHIPPY_CACHE_DIR=""), timeout=TIMEOUT,
                         capture_output=True)
    if run.returncode != 1:
        raise ValueError(("fresh", run.returncode, run.stderr))
    return canonical_json(run.stdout)


@contextmanager
def stream(root, cache="", *, scans=32, mib=2048):
    env = dict(os.environ, WHIPPY_CACHE_DIR=str(cache), WHIPPY_METRICS="1",
               WHIPPY_SESSION_SCANS=str(scans), WHIPPY_SESSION_RSS_MIB=str(mib))
    with tempfile.TemporaryFile() as log, subprocess.Popen(
            [BINARY, root, "--serve", "--evidence"], stdin=subprocess.PIPE,
            stdout=subprocess.PIPE, stderr=log, env=env, start_new_session=True) as child:
        offset, previous, sequence = 0, None, 0

        def scan(label, clean, state, edits=0, retention="kept", hits=0, site=2,
                 unresolved=False, mode_hits=None):
            nonlocal offset, previous, sequence
            child.stdin.write(b"scan\n")
            child.stdin.flush()
            observed = canonical_json(response(child.stdout, TIMEOUT))
            same_report(clean, observed, label)
            report = json.loads(observed)
            sites = [(d["path"], d["line"], d["mode"]) for d in report["diagnostics"]
                     if d["code"] == "clippy::unwrap_used" and d["path"].startswith("user")]
            expected = [("user0/src/lib.rs", site, "normal")] if site else []
            if sites != expected or not any(d["mode"] == "test" and
                                             d["code"] == "clippy::expect_used"
                                             for d in report["diagnostics"]):
                raise ValueError((label, sites, expected))
            if unresolved and not any(g["kind"] == "unanswered" and
                                      g["path"] == "user0/src/lib.rs"
                                      for g in report["configuration_gaps"]):
                raise ValueError((label, "expected unresolved call", report["configuration_gaps"]))
            log.seek(offset)
            output = log.read().decode()
            offset = log.tell()
            sequence += 1
            rows = [json.loads(line.removeprefix(PREFIX)) for line in output.splitlines()
                    if line.startswith(PREFIX)]
            if len(rows) != 1:
                raise ValueError((label, "expected one database observation", output))
            row, = rows
            metrics = batches(output)
            if (row["sequence"], row["state"], row["edits"], row["retention"]) != (
                    sequence, state, edits, retention):
                raise ValueError((label, "state", row))
            if row["rss_kib"] <= 0 or row["source_loads"] != 1:
                raise ValueError((label, "resources", row))
            if (previous == row["database"]) != (state == "reused"):
                raise ValueError((label, "unexpected database identity", previous, row))
            previous = row["database"]
            requested = sum(m["questions"] for m in metrics.values())
            reused = sum(m["reused"] for m in metrics.values())
            if reused != hits or row["executed_questions"] != requested - hits:
                raise ValueError((label, "executions", metrics, row))
            if mode_hits is not None:
                actual_hits = {mode: batch["reused"] for mode, batch in metrics.items()}
                if actual_hits != mode_hits:
                    raise ValueError((label, "reuse by mode", actual_hits, mode_hits))
            if not cache and any(m["access"] != "disabled" for m in metrics.values()):
                raise ValueError((label, "unexpected disk use", metrics))
            print(label, state, edits, retention, "executed", requested - hits, flush=True)

        try:
            yield scan
            child.stdin.close()
            if child.wait(timeout=TIMEOUT) != 1 or child.stdout.read():
                raise ValueError("unexpected session exit")
        finally:
            if child.poll() is None:
                os.killpg(child.pid, signal.SIGKILL)
                child.wait()


def shard_keys(directory, mode):
    keys = {}
    for shard in directory.rglob(f"{mode}.*.answers"):
        # Each shard has a 32-byte tag followed by JSON key/reply pairs.
        for key, reply in json.loads(shard.read_bytes()[32:]):
            key = bytes(key)
            if key in keys or reply["status"] != "facts":
                raise ValueError((mode, "unexpected fixture cache record", key.hex()))
            keys[key] = len(reply["facts"])
    return keys


def check(directory):
    root = directory / "workspace"
    provider = generate(root, 1, 0)
    user = root / "user0/src/lib.rs"
    extra = provider.with_name("support.rs")
    manifest = root / "provider/Cargo.toml"
    original = manifest.read_text()
    provider.write_text(PUBLIC)
    baseline = reference(root)
    # Independent observation inventory for the public-provider control.
    # Keep parameterized wants distinct, including the alias threshold.
    expected = {
        "independent/src/lib.rs": PUBLIC_CALL,
        "independent/src/checks.rs": PUBLIC_CALL,
        "user0/src/lib.rs": PUBLIC_CALL,
        "provider/src/lib.rs": PUBLIC_RETURN * 2,
    }
    evidence = json.loads(baseline)["evidence"]
    for rows in evidence.values():
        for row in rows:
            want = row["ask"]["want"]
            if isinstance(want, dict):
                row["ask"]["want"] = json.dumps(want, sort_keys=True)
    require_questions(evidence, expected)
    # A same-size substitution must fail even if every shard total matches.
    changed_kind = json.loads(json.dumps(evidence))
    changed_kind["provider/src/lib.rs"][0]["ask"]["want"] = "unexpected_question"
    try:
        require_questions(changed_kind, expected)
    except ValueError:
        pass
    else:
        raise ValueError("accepted an unexpected query of equal size")
    with stream(root) as scan:
        scan("first", baseline, "cold")
        scan("idle", baseline, "reused")
        private = PUBLIC.replace("11", "12")
        provider.write_text(private)
        changed = reference(root)
        scan("same size private", changed, "reused", 1)
        provider.write_text(private.replace("81", "82"))
        scan("same size public", reference(root), "reused", 1)
        provider.write_text(CUSTOM)
        scan("signature", reference(root), "reused", 1, site=None)
        provider.write_text(PUBLIC)
        scan("revert", baseline, "reused", 1)
        user.write_text("\n" + USER)
        scan("shift", reference(root), "reused", 1, site=3)
        user.write_text(USER.replace("::get", "::absent"))
        missing = reference(root)
        scan("unresolved", missing, "reused", 1, site=None, unresolved=True)
        scan("unresolved repeat", missing, "reused", site=None, unresolved=True)
        user.write_text(USER)
        scan("resolved", baseline, "reused", 1)
        provider.write_text(MACRO)
        scan("macro defined", reference(root), "reused", 1)
        provider.write_text(MACRO.replace("Option<u8>", "Wrapped"))
        scan("macro changed", reference(root), "reused", 1, site=None)
        provider.write_text("mod support; pub use support::get;\n")
        extra.write_text(PROVIDER)
        scan("module added", reference(root), "files_changed")
        extra.unlink()
        scan("module deleted", reference(root), "files_changed", site=None)
        provider.write_text(CONDITIONAL)
        manifest.write_text(original + '\n[features]\nalternate=[]\ndefault=[]\n')
        scan("feature declared", reference(root), "project_changed")
        manifest.write_text(manifest.read_text().replace("default=[]", 'default=["alternate"]'))
        scan("feature enabled", reference(root), "project_changed", site=None)
        manifest.write_text(original)
        provider.write_text(PUBLIC)
        scan("manifest restored", baseline, "project_changed")
    # The independent library and its test survive a provider edit. The
    # provider exports two functions and its consumer contributes one call.
    independent = {"normal": len(PUBLIC_CALL), "test": 2 * len(PUBLIC_CALL)}
    full = {mode: count + 2 * len(PUBLIC_RETURN) + len(PUBLIC_CALL)
            for mode, count in independent.items()}
    cache = directory / "cache"
    modes = ("normal", "test")
    with stream(root, cache, scans=2) as scan:
        scan("disk cold", baseline, "cold")
        initial_keys = {mode: shard_keys(cache, mode) for mode in modes}
        require_disk_census({mode: keys.values() for mode, keys in initial_keys.items()})
        scan("disk hit", baseline, "reused", hits=sum(full.values()), mode_hits=full,
             retention="scan_limit")
        if initial_keys != {mode: shard_keys(cache, mode) for mode in modes}:
            raise ValueError("disk hit changed shard keys")
        provider.write_text(private)
        scan("disk partial after eviction", changed, "cold",
             hits=sum(independent.values()), mode_hits=independent)
        changed_keys = {mode: shard_keys(cache, mode) for mode in modes}
        # Only shards written by the changed scan replace earlier entries.
        # The restored request may reuse any of its original keys still on disk.
        restorable = {
            mode: sum(count for key, count in initial_keys[mode].items()
                      if key in changed_keys[mode])
            for mode in modes
        }
        provider.write_text(PUBLIC)
        scan("disk reversal with database", baseline, "reused", 1,
             hits=sum(restorable.values()), mode_hits=restorable, retention="scan_limit")
        for mode, original in initial_keys.items():
            current = shard_keys(cache, mode)
            if any(current.get(key) != count for key, count in original.items()):
                raise ValueError((mode, "restored keys were not all retained"))
    with stream(root, mib=1) as scan:
        scan("memory", baseline, "cold", retention="rss_limit")
        scan("memory evicted", baseline, "cold", retention="rss_limit")
    if (root / "target").exists():
        raise ValueError("unexpected build artifacts")


if __name__ == "__main__":
    with tempfile.TemporaryDirectory(dir="scratch") as temporary:
        check(Path(temporary).resolve())
