"""Compare native and profile observations on cold, warm and switched caches."""
from collections import Counter
import json
import os
from pathlib import Path
import shutil
import subprocess
import tempfile

from live import reference_levels
from mode_requests import capture_protocol


def scan(root, profile, cache, expected, lints, *, levels=()):
    flags = [f"--compat={profile}"] if profile else []
    result = subprocess.run(["target/release/whippy", root, "--message-format=json", *levels, *flags],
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


# Isolate the explicit numeric lint from differing profile defaults.
NUMERIC_LEVELS = ("-A", "clippy::all", "-A", "unused_must_use")
NUMERIC_SPANS = ((59, 89), (94, 115), (120, 150), (184, 202), (233, 317),
                 (322, 355), (360, 392), (397, 428), (559, 638))


def verify_numeric_requests(requests):
    native, clippy, nagz = requests
    if native != nagz or native[0] != clippy[0]:
        raise ValueError("expected one graph and identical native and nagz requests")
    for (_, queries), want in ((native, "numeric_fallback"), (clippy, "clippy_closure_outputs")):
        if [q["unit"]["mode"] for q in queries] != ["normal", "test"]:
            raise ValueError("expected one normal and one test request")
        if queries[0]["unit"]["cfg"] == queries[1]["unit"]["cfg"]:
            raise ValueError("normal and test cfg identities must differ")
        expected = [{"span": {"start": start, "end": end}, "want": want}
                    for start, end in NUMERIC_SPANS]
        for query, original in zip(queries, native[1], strict=True):
            if query != dict(original, asks=expected):
                raise ValueError(("unexpected numeric request", query))


def verify_query_identity(root, lints, native, driver):
    requests = []
    for flags in ((), ("--compat=clippy",), ("--compat=nagz",)):
        _, _, payload = capture_protocol(root, *NUMERIC_LEVELS, *flags)
        graph, *queries = map(json.loads, payload.splitlines())
        requests.append((graph, queries))
    verify_numeric_requests(requests)
    cache = root / "numeric-cache"
    default, _ = scan(root, None, "", native, lints, levels=NUMERIC_LEVELS)
    reference, _ = scan(root, "clippy", "", driver, lints, levels=NUMERIC_LEVELS)
    for profile, expected, baseline, wanted in [
        (None, native, default, 0), ("clippy", driver, reference, 0),
        ("clippy", driver, reference, 2), ("nagz", native, default, 2),
        (None, native, default, 2),
    ]:
        report, hits = scan(root, profile, cache, expected, lints, levels=NUMERIC_LEVELS)
        if report != baseline or hits != wanted:
            raise ValueError(("isolated numeric cache", profile, hits, wanted, report == baseline))
    print("Both numeric modes share native and nagz requests and distinguish Clippy.")


def compare_profiles(source, lints, native, known, *, verify_requests=False):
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
        if verify_requests:
            verify_query_identity(root, lints, native, driver)
        cache = root / "cache"
        default, _ = scan(root, None, "", native, lints)
        reference, _ = scan(root, "clippy", "", driver, lints)
        nagz, _ = scan(root, "nagz", "", native, lints)
        # Distinct default lint sets can require distinct worker questions.
        for profile, expected, baseline, wanted in [
            (None, native, default, (0,)), ("clippy", driver, reference, (0,)),
            ("clippy", driver, reference, (2,)), ("nagz", native, nagz, (0,)),
            ("nagz", native, nagz, (2,)), (None, native, default, (1, 2)),
        ]:
            report, hits = scan(root, profile, cache, expected, lints)
            if report != baseline or hits not in wanted:
                raise ValueError(("profile cache", profile, hits, wanted, report == baseline))
        print(source.name, native.total(), "native", driver.total(), "Clippy, cache switches checked")
        return reference
