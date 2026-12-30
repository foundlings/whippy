"""Exercise disk reuse across processes with a dependency-only source edit."""
import argparse
import json
import os
import re
import subprocess
import time

from replay_directory import replay_directory


def run_checks(root):
    store = root / "cache"
    env = dict(os.environ, WHIPPY_CACHE_DIR=str(store), WHIPPY_TRACE="1", CARGO_NET_OFFLINE="true")
    (root / "src").mkdir()
    (root / "Cargo.toml").write_text('[workspace]\n[package]\nname="reuse"\nversion="0.1.0"\nedition="2024"\n')
    (root / "src/lib.rs").write_text("""#![deny(clippy::unwrap_used)]
mod provider;
pub fn read() -> u8 { provider::get().unwrap() }
""")
    provider = root / "src/provider.rs"
    provider.write_text("pub fn get() -> Option<u8> { Some(1) }\n")
    subprocess.run(["cargo", "generate-lockfile", "--offline"], cwd=root, check=True)


    def run(label, hit, codes, expect_source_steps=False):
        start = time.monotonic()
        process = subprocess.run(["target/release/whippy", root, "--message-format=json"],
                                 env=env, capture_output=True)
        trace = process.stderr.decode()
        report = json.loads(process.stdout)
        print(label, round(time.monotonic() - start, 3), root, flush=True)
        if process.returncode not in (0, 1, 3) or [d["code"] for d in report["diagnostics"]] != codes:
            raise ValueError(report["diagnostics"])
        if ("semantic cache hit" in trace) != hit:
            raise ValueError((label, trace))
        for step in ("ModuleLookup", "EditionSelection", "ParseValidation"):
            match = re.search(rf"trace {step}: ([0-9]+) in", trace)
            if expect_source_steps and (match is None or int(match.group(1)) == 0):
                raise ValueError((label, step, trace))
            if hit and match is not None:
                raise ValueError((label, f"warm cache hit unexpectedly traced {step}", trace))
        return report


    expected = ["clippy::unwrap_used"]
    if run("cold", False, expected, True) != run("warm", True, expected):
        raise ValueError("cache changed report")
    provider.write_text("""pub struct Custom;
impl Custom { pub fn unwrap(self) -> u8 { 2 } }
pub fn get() -> Custom { Custom }
""")
    run("edited provider", False, [])
    run("reused edit", True, [])
    entries = list(store.glob("*.answers"))
    if not 1 <= len(entries) <= 64 or any(p.stat().st_size > 16 * 1024**2 for p in entries):
        raise ValueError(entries)
    for path in entries:
        path.write_bytes(b"truncated")
    run("damaged", False, [])
    env["WHIPPY_CACHE_DIR"] = ""
    run("disabled", False, [], True)


def main(argv=None):
    parser = argparse.ArgumentParser(description=__doc__)
    parser.add_argument("--keep-replay", action="store_true",
                        help="print and retain the temporary project and cache")
    args = parser.parse_args(argv)
    with replay_directory("reuse.", keep=args.keep_replay) as directory:
        run_checks(directory.resolve())


if __name__ == "__main__":
    main()
