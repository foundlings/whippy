"""Exercise driver level ordering on isolated, original inputs."""
from collections import Counter
import json
import os
from pathlib import Path
import subprocess
import tempfile

from edit_observations import batches
from nagz_differential import Finding, parse_nagz, parse_whippy, require
from nagz_inventory import check_binary

BINARY = Path("target/release/whippy").resolve()
LINT = "clippy::too_many_arguments"
SOURCE = """pub fn check(a:u8,b:u8,c:u8,d:u8,e:u8,f:u8,g:u8,h:u8) -> [u8;8] { [a,b,c,d,e,f,g,h] }
"""
MANIFEST = '[workspace]\n[package]\nname="levels"\nversion="0.1.0"\nedition="2024"\n'


def prepare(root):
    (root / "src").mkdir(parents=True)
    (root / "Cargo.toml").write_text(MANIFEST)
    (root / "Cargo.lock").write_text('version = 4\n[[package]]\nname = "levels"\nversion = "0.1.0"\n')
    (root / "src/lib.rs").write_text(SOURCE)


def run(root, command, *, cache="", stdin=""):
    return subprocess.run(command, cwd=root, capture_output=True, text=True, input=stdin, timeout=120,
                          env=dict(os.environ, WHIPPY_CACHE_DIR=str(cache), CARGO_NET_OFFLINE="true",
                                   WHIPPY_METRICS="1", CLIPPY_CONF_DIR=str(root)))


def whippy(root, flags, *, profile="clippy", cache="", serve=False):
    command = [BINARY, ".", "--message-format=json", "--compat=" + profile, *flags]
    if serve:
        command.append("--serve")
    result = run(root, command, cache=cache, stdin="scan\nscan\n" if serve else "")
    lines = result.stdout.splitlines()
    if len(lines) != (2 if serve else 1) or len(set(lines)) != 1:
        raise ValueError((command, lines[:1]))
    return parse_whippy(result.returncode, lines[0], profile=True), json.loads(lines[0]), result


def clippy(root, flags):
    result = run(root, ["clippy-driver", "--edition=2024", "--crate-type=lib", "--emit=metadata",
                        "--error-format=json", *flags, "src/lib.rs"])
    sites = Counter()
    for line in result.stderr.splitlines():
        item = json.loads(line)
        if item["level"] not in ("error", "warning"):
            continue
        if not item.get("code"):
            if item["message"].startswith(("aborting due to", "1 warning emitted")):
                continue
            raise ValueError(item)
        for span in item["spans"]:
            if span["is_primary"]:
                sites[Finding(item["code"]["code"], span["file_name"], span["line_start"],
                              span["column_start"], item["level"])] += 1
    if result.returncode != int(any(site.level == "error" for site in sites)):
        raise ValueError((flags, sites, result.stderr[:240]))
    return sites


def verify_access(output, expected):
    for mode, row in batches(output, {"normal", "test"}).items():
        if row["access"] != expected:
            raise ValueError((mode, expected, row))


def levels(directory):
    root, oracle = directory / "scan", directory / "reference"
    prepare(root)
    prepare(oracle)
    nagz = os.environ.get("WHIPPY_NAGZ")
    if nagz:
        nagz = Path(nagz).resolve()
        check_binary(nagz)
    for option, level in zip("AWDF", [None, "warning", "error", "error"]):
        flags = ["-" + option, LINT]
        expected = Counter([Finding(LINT, "src/lib.rs", 1, 1, level)] if level else [])
        require(flags, expected, clippy(oracle, flags))
        if nagz:
            # Each black-box observation gets an empty, private cache.
            fresh = directory / ("nagz-" + option)
            prepare(fresh)
            result = run(fresh, [nagz, "--threads", "1", *flags])
            reference = parse_nagz(result.returncode, result.stdout, result.stderr)
            require(flags, Counter([Finding(LINT, "src/lib.rs", 1, 8, level)] if level else []),
                    reference)
            require(flags, reference, whippy(root, flags, profile="nagz")[0])
        require(flags, expected, whippy(root, flags)[0])

    (root / "Cargo.toml").write_text(MANIFEST + '[lints.clippy]\ntoo_many_arguments="allow"\n')
    dash = LINT.replace("_", "-")
    for source, flags, severity in [
            ("", ["-W" + dash], "warning"),
            ("", ["--warn", LINT, "-Dwarnings"], "error"),
            ("", ["-D", LINT, "-Awarnings"], "error"),
            ("", ["-Dclippy::complexity", "-A" + LINT], None),
            ("", ["-Aclippy::all", "--deny=" + dash], "error"),
            ("", ["-D" + dash, "--warn=clippy::complexity"], "warning"),
            ("", ["--forbid", dash], "error"),
            ("", ["-D" + dash, "--allow", LINT], None),
            ("#[allow(clippy::too_many_arguments)]\n", ["-D" + dash], None),
            ("#[expect(clippy::too_many_arguments)]\n", ["-W" + LINT], None),
            ("#[warn(clippy::too_many_arguments)]\n", ["-A" + LINT], "warning"),
    ]:
        for place in [root, oracle]:
            (place / "src/lib.rs").write_text(source + SOURCE)
        reference = clippy(oracle, ["-A", LINT, *flags])
        site = Finding(LINT, "src/lib.rs", 2 if source else 1, 1, severity)
        require((source, flags), Counter([site] if severity else []), reference)
        require((source, flags), reference, whippy(root, flags, serve=True)[0])

    for place in [root, oracle]:
        (place / "src/lib.rs").write_text(SOURCE + "#[allow(clippy::missing_safety_doc)]\npub unsafe fn marker() {}\n")
    mixed = ["--warn", LINT, "-Wunsafe-code", "-Dwarnings"]
    reference = clippy(oracle, ["-A", LINT, *mixed])
    require("mixed driver", Counter([Finding(LINT, "src/lib.rs", 1, 1, "error"),
                                     Finding("unsafe_code", "src/lib.rs", 3, 1, "error")]), reference)
    require("mixed scan", reference, whippy(root, mixed)[0])

    (root / "src/lib.rs").write_text(SOURCE)
    for name in ("clippy::missing_control", "missing_check"):
        _, report, _ = whippy(root, ["--deny", name])
        if {"kind": "untracked", "lint": name} not in report["configuration_gaps"]:
            raise ValueError(("missing unknown selector gap", name))
    for invalid in [["--deny"], ["--warn="], ["-F", "--serve"], ["-A", ""],
                    ["--forbid", "clippy::"], ["-Wbad name"], ["--traversal-only", "-Dwarnings"]]:
        result = run(root, [BINARY, ".", "--message-format=json", *invalid])
        if result.returncode != 2 or json.loads(result.stdout)["diagnostics"][0]["code"] != "arguments":
            raise ValueError((invalid, result.returncode, result.stdout[:170]))

    method = "clippy::unwrap_used"
    (root / "src/lib.rs").write_text("pub fn read(x: Option<u8>) -> u8 { x.unwrap() }\n")
    for option, severity, access in [("-W", "warning", "miss"), ("-D", "error", "hit"),
                                    ("-W", "warning", "hit")]:
        flags = [option, method]
        sites, cached, process = whippy(root, flags, cache=directory / "cache")
        require(flags, Counter([Finding(method, "src/lib.rs", 1, 36, severity)]), sites)
        verify_access(process.stderr, access)
        if cached != whippy(root, flags)[1]:
            raise ValueError(("changed cached report", option))
    if (root / "target").exists():
        raise ValueError("scanner wrote build artifacts")
    print("levels verified for Clippy" + (" and nagz" if nagz else "") +
          ", ordering, scopes, serving and cached severity checked")


if __name__ == "__main__":
    with tempfile.TemporaryDirectory(dir="scratch") as directory:
        levels(Path(directory).resolve())
