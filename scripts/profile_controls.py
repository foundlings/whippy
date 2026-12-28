"""Compare native and profile observations on cold, warm and switched caches."""
from collections import Counter
import json
import os
from pathlib import Path
import shutil
import subprocess
import tempfile

from live import reference_levels


def scan(root, profile, cache, expected, lints):
    flags = [f"--compat={profile}"] if profile else []
    result = subprocess.run(["target/release/whippy", root, "--message-format=json", *flags],
                            capture_output=True, env=dict(os.environ, WHIPPY_CACHE_DIR=str(cache),
                            WHIPPY_TRACE="1", CARGO_NET_OFFLINE="true"), timeout=150)
    status = 1 if profile is None else int(any(level == "error" for *_, level in expected))
    report = json.loads(result.stdout)
    observed = Counter((d["code"], d["line"], d["column"], d["severity"])
                       for d in report["diagnostics"] if d["code"] in lints)
    if observed != expected:
        raise ValueError((profile, "missing", expected - observed, "extras", observed - expected))
    if result.returncode != status:
        raise ValueError((profile, result.returncode, result.stdout[:180]))
    return report, result.stderr.count(b"semantic cache hit")


def compare_profiles(source, lints, native, known):
    driver = Counter((site.lint, site.line, site.column, level)
                     for site, level in reference_levels(source) if site.lint in lints)
    if driver != known:
        raise ValueError(("driver controls changed", known - driver, driver - known))
    with tempfile.TemporaryDirectory(dir="scratch") as directory:
        root = Path(directory).resolve()
        (root / "src").mkdir()
        shutil.copyfile(source, root / "src/main.rs")
        (root / "Cargo.toml").write_text(
            '[workspace]\n[package]\nname="profile_probe"\nversion="0.1.0"\nedition="2024"\n')
        (root / "Cargo.lock").write_text(
            'version = 4\n[[package]]\nname = "profile_probe"\nversion = "0.1.0"\n')
        cache = root / "cache"
        default, _ = scan(root, None, "", native, lints)
        reference, _ = scan(root, "clippy", "", driver, lints)
        for profile, expected, baseline, warm in [
            (None, native, default, False), ("clippy", driver, reference, False),
            ("clippy", driver, reference, True), ("nagz", native, default, False),
            (None, native, default, True),
        ]:
            report, hits = scan(root, profile, cache, expected, lints)
            if report != baseline or bool(hits) != warm:
                raise ValueError(("profile cache", profile, hits, warm, report == baseline))
        print(source.name, native.total(), "native", driver.total(), "Clippy, cache switches checked")
        return reference
