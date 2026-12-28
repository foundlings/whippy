"""Compare cast policy and exercise cache invalidation across profile changes."""
from collections import Counter
import json
import os
from pathlib import Path
import shutil
import subprocess
import tempfile

from live import reference_levels

source = Path("corpus/typed/profile_casts.rs")
truncation = "clippy::cast_possible_truncation"
sign = "clippy::cast_sign_loss"
known = Counter((truncation, n, 13, "warning") for n in (5, 6, 7, 9, 11, 13, 14, 17, 20))
known.update((sign, n, 17, "error") for n in (25, 26))
native = Counter((truncation, n, 13, "warning") for n in (6, 7, 20))
driver = Counter((site.lint, site.line, site.column, level) for site, level in reference_levels(source)
                 if site.lint in (truncation, sign))
if driver != known:
    raise ValueError(("driver controls changed", driver))


def scan(root, profile, cache, expected):
    flags = [f"--compat={profile}"] if profile else []
    result = subprocess.run(["target/release/whippy", root, "--message-format=json", *flags],
                            capture_output=True, env=dict(os.environ, WHIPPY_CACHE_DIR=str(cache),
                            WHIPPY_TRACE="1", CARGO_NET_OFFLINE="true"), timeout=150)
    if result.returncode != (0 if profile == "nagz" else 1):
        raise ValueError((profile, result.returncode, result.stdout[:180]))
    report = json.loads(result.stdout)
    observed = Counter((d["code"], d["line"], d["column"], d["severity"])
                       for d in report["diagnostics"] if d["code"] in (truncation, sign))
    if observed != expected:
        raise ValueError((profile, "missing", expected - observed, "extras", observed - expected))
    return report, result.stderr.count(b"semantic cache hit")


with tempfile.TemporaryDirectory(dir="scratch") as directory:
    root = Path(directory).resolve()
    (root / "src").mkdir()
    shutil.copyfile(source, root / "src/main.rs")
    (root / "Cargo.toml").write_text(
        '[workspace]\n[package]\nname="cast_probe"\nversion="0.1.0"\nedition="2024"\n')
    (root / "Cargo.lock").write_text(
        'version = 4\n[[package]]\nname = "cast_probe"\nversion = "0.1.0"\n')
    cache = root / "cache"
    default, _ = scan(root, None, "", native)
    reference, _ = scan(root, "clippy", "", driver)
    for profile, expected, baseline, warm in [
        (None, native, default, False), ("clippy", driver, reference, False),
        ("clippy", driver, reference, True), ("nagz", native, default, False),
        (None, native, default, True),
    ]:
        report, hits = scan(root, profile, cache, expected)
        if report != baseline or bool(hits) != warm:
            raise ValueError(("profile cache", profile, hits, warm, report == baseline))
    print("cast profiles", native.total(), "native", driver.total(), "Clippy, cache switches checked")
