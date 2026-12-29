"""Check resolved written todo calls against pinned Clippy and Nagz."""
import argparse
from collections import Counter
import json
import os
from pathlib import Path
import subprocess
import tempfile

from edit_observations import response
from nagz_differential import Finding, check_binary, parse_nagz, require
from rule_controls import driver, locations

LINT = "clippy::todo"
PATH = "src/lib.rs"
SOURCE = """#![warn(clippy::todo)]
pub fn statement() {
    todo!("planned work");
}

pub fn tail() {
    todo!("planned work")
}

pub const fn deferred() {
    core::todo!()
}

pub fn renamed() {
    use core::todo as postponed;
    postponed!()
}

#[deny(clippy::todo)]
pub fn urgent() {
    todo!()
}

#[allow(clippy::todo)]
pub fn quiet() {
    todo!()
}

pub fn nested() -> Option<u8> {
    Some(todo!())
}

fn main() {}
"""
SHADOW = """
pub fn local() {
    macro_rules! todo { () => { () }; }
    todo!()
}
"""


def expected(rows):
    return Counter(Finding(LINT, PATH, line, col, severity) for line, col, severity in rows)


def references(directory, root, nagz, name, code, left, right, env):
    require((name, "Clippy"), left, Counter({
        finding._replace(path=PATH): count
        for finding, count in locations(driver(directory, code, {LINT})).items()
    }))
    (root / PATH).write_text(code)
    result = subprocess.run([nagz, "--threads", "1"], cwd=root, env=env,
                            capture_output=True, text=True, timeout=45)
    require((name, "Nagz"), right, Counter({
        finding: count for finding, count in parse_nagz(
            result.returncode, result.stdout, result.stderr).items() if finding.lint == LINT
    }))


def check(root, whippy, profile, expected_sites, code, env):
    (root / PATH).write_text(code)
    result = subprocess.run([whippy, root, f"--compat={profile}", "--message-format=json"],
                            env=env, timeout=120, capture_output=True)
    report = json.loads(result.stdout)
    actual = Counter(Finding(d["code"], d["path"], d["line"], d["column"], d["severity"])
                     for d in report["diagnostics"] if d["code"] == LINT)
    require((profile, "locations"), expected_sites, actual)
    if result.returncode != int(any(d["severity"] == "error" for d in report["diagnostics"])):
        raise ValueError((profile, result.returncode))
    if (root / "target").exists():
        raise ValueError("unexpected project build output")
    return report


def served(root, whippy, profile, states, env):
    command = [whippy, root, f"--compat={profile}", "--serve"]
    env = dict(env, WHIPPY_CACHE_DIR=str(root.parent / f"cache-{profile}"))
    with subprocess.Popen(command, env=env, stdin=subprocess.PIPE, stdout=subprocess.PIPE) as child:
        try:
            for code, clean in states:
                (root / PATH).write_text(code)
                child.stdin.write(b"scan\n")
                child.stdin.flush()
                require((profile, "served report"), clean, json.loads(response(child.stdout, 120)))
            child.stdin.close()
            if child.wait(timeout=120) != 1 or child.stdout.read():
                raise ValueError((profile, "invalid served exit"))
        finally:
            if child.poll() is None:
                child.kill()
                child.wait()


def run(nagz, whippy, reference_only):
    check_binary(nagz)
    env = dict(os.environ, CARGO_NET_OFFLINE="true", WHIPPY_CACHE_DIR="")
    positive = expected([(3, 5, "warning"), (7, 5, "warning"), (11, 5, "warning"),
                         (16, 5, "warning"), (21, 5, "error"), (30, 10, "warning")])
    narrow = expected([(11, 5, "warning"), (16, 5, "warning")])
    changed = SOURCE.replace('    todo!("planned work");', "    ()")
    edited = positive - expected([(3, 5, "warning")])
    with tempfile.TemporaryDirectory(dir="scratch") as folder:
        directory = Path(folder).resolve()
        root = directory / "package"
        (root / "src").mkdir(parents=True)
        (root / "Cargo.toml").write_text('[workspace]\n[package]\nname="control"\nversion="0.1.0"\nedition="2024"\n[lints.clippy]\ntodo="warn"\n')
        (root / "Cargo.lock").write_text('version = 4\n[[package]]\nname="control"\nversion="0.1.0"\n')
        for name, code, left, right in [
            ("standard", SOURCE, positive, positive), ("edited", changed, edited, edited),
            ("local only", SHADOW + "\nfn main() {}\n", Counter(), Counter()),
            ("separate local shadow", SOURCE + SHADOW, positive, narrow),
        ]:
            references(directory, root, nagz, name, code, left, right, env)
        if reference_only:
            return
        for profile in ("clippy", "nagz"):
            before = check(root, whippy, profile, positive, SOURCE, env)
            after = check(root, whippy, profile, edited, changed, env)
            check(root, whippy, profile, Counter(), SHADOW + "\nfn main() {}\n", env)
            check(root, whippy, profile, positive, SOURCE + SHADOW, env)
            served(root, whippy, profile, [(SOURCE, before), (changed, after), (SOURCE, before)], env)
    print("Standard todo sites, local shadow difference and served reversals verified.")


if __name__ == "__main__":
    parser = argparse.ArgumentParser(description=__doc__)
    parser.add_argument("nagz", type=Path)
    parser.add_argument("--whippy", type=Path, default=Path("target/release/whippy"))
    parser.add_argument("--reference-only", action="store_true")
    args = parser.parse_args()
    run(args.nagz.resolve(), args.whippy.resolve(), args.reference_only)
