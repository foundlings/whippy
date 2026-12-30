"""Replay changed-diagnostic behavior with the digest-pinned release."""
import argparse
from collections import Counter
import json
import os
from pathlib import Path
import re
import subprocess
import tempfile
from typing import NamedTuple

from nagz_differential import Finding, check_binary, parse_whippy, require

OUTPUT = Path("docs/nagz-base.md")
FLAGS = ("-W", "clippy::print_stdout", "-W", "clippy::print_stderr")
SUMMARY = re.compile(
    r"base=([0-9a-f]{40}) changed=(\d+) base_files=(\d+) head_files=(\d+) "
    r"cache_hits=(\d+) added=(\d+) threads=1 total_ms=\d+\n"
)
DIAGNOSTIC = re.compile(
    r"(warning|error): ([^\n]+)\n  --> (src/[a-z]+\.rs):(\d+):(\d+)\n"
    r"  = note: `(clippy::[a-z_]+)`: (\d+) in `([a-z]+)`, (\d+) at the base\n\n"
)
LEFT = 'pub fn left() { println!("left"); }\n'
RIGHT = 'pub fn right() { println!("right"); }\n'
NEW = 'pub fn new() { println!("new"); }\n'


class Delta(NamedTuple):
    finding: Finding
    message: str
    owner: str
    current: int
    previous: int


def warning(file, line, column, owner, current=1, previous=0, *, stderr=False):
    stream = "stderr" if stderr else "stdout"
    macro = "eprintln" if stderr else "println"
    return Delta(Finding(f"clippy::print_{stream}", f"src/{file}.rs", line, column, "warning"),
                 f"use of `{macro}!`", owner, current, previous)


def parse_base(result, commit):
    summary = SUMMARY.fullmatch(result.stderr)
    if summary is None or summary[1] != commit:
        raise ValueError(("unexpected base summary", result.stderr))
    found = Counter()
    at = 0
    while at < len(result.stdout):
        match = DIAGNOSTIC.match(result.stdout, at)
        if match is None:
            raise ValueError(("unparsed base diagnostic", result.stdout[at:]))
        level, message, path, line, col, lint, current, owner, previous = match.groups()
        finding = Finding(lint, path, int(line), int(col), level)
        found[Delta(finding, message, owner, int(current), int(previous))] += 1
        at = match.end()
    require("base diagnostic count", int(summary[6]), found.total())
    require("base exit", int(any(row.finding.level == "error" for row in found)), result.returncode)
    return int(summary[2]), found


def git(root, *args):
    return subprocess.check_output(
        ["git", "-c", "core.hooksPath=/dev/null", *args],
        cwd=root, text=True, timeout=30,
    ).strip()


def prepare(root):
    (root / "src").mkdir()
    (root / "Cargo.toml").write_text(
        '[workspace]\n[package]\nname="probe"\nversion="0.1.0"\nedition="2024"\n'
        '[lib]\ntest=false\ndoctest=false\n'
    )
    (root / "Cargo.lock").write_text('version=4\n[[package]]\nname="probe"\nversion="0.1.0"\n')
    (root / "src/lib.rs").write_text("mod left;\nmod right;\n")
    (root / "src/left.rs").write_text(LEFT)
    (root / "src/right.rs").write_text(RIGHT)
    git(root, "init", "-q", "--template=")
    git(root, "add", ".")
    git(root, "-c", "user.name=Fixture", "-c", "user.email=fixture@example.invalid",
        "-c", "commit.gpgsign=false", "commit", "-qm", "base")
    return git(root, "rev-parse", "HEAD")


def compare(nagz, scanner):
    check_binary(nagz)
    with tempfile.TemporaryDirectory(dir="scratch") as directory:
        root = Path(directory).resolve()
        commit = prepare(root)
        env = dict(os.environ, WHIPPY_CACHE_DIR="", CARGO_NET_OFFLINE="true")

        def run(binary, *args):
            return subprocess.run([binary, *args], cwd=root, env=env,
                                  capture_output=True, text=True, timeout=180)

        rows = []

        def scan(label, changed, expected):
            result = run(nagz, "--threads", "1", *FLAGS, "--base", "HEAD")
            change_count, delta = parse_base(result, commit)
            require(f"{label} changed paths", changed, change_count)
            require(f"{label} pinned release diagnostics", Counter(expected), delta)
            reference = Counter({row.finding: count for row, count in delta.items()})
            counts = []
            for selection in ((), ("--changed", "HEAD"), ("--base", "HEAD")):
                actual = run(scanner, "--compat=nagz", "--message-format=json", *FLAGS, *selection)
                observed = parse_whippy(actual.returncode, actual.stdout, profile=True)
                counts.append(f"{observed.total()} / {(reference & observed).total()}")
            rows.append(f"| {label} | {changed} | {reference.total()} | {' | '.join(counts)} |")

        left = root / "src/left.rs"
        scan("Clean HEAD", 0, ())
        for label, content, expected in (
            ("Shifted warning", '\npub fn left() { println!("edited"); }\n', ()),
            ("Added occurrence", 'pub fn left() { println!("first"); println!("second"); }\n',
             (warning("left", 1, 17, "left", 2, 1), warning("left", 1, 36, "left", 2, 1))),
            ("Changed lint", 'pub fn left() { eprintln!("left"); }\n',
             (warning("left", 1, 17, "left", stderr=True),)),
            ("Changed function", 'pub fn another() { println!("left"); }\n',
             (warning("left", 1, 20, "another"),)),
            ("Removed warning", 'pub fn left() {}\n', ()),
        ):
            left.write_text(content)
            scan(label, 1, expected)
        left.write_text(LEFT)
        new = root / "src/new.rs"
        new.write_text(NEW)
        scan("Untracked Rust file", 1, (warning("new", 1, 16, "new"),))
        git(root, "add", "src/new.rs")
        scan("Staged Rust file", 1, (warning("new", 1, 16, "new"),))
        git(root, "reset", "-q", "HEAD", "--", "src/new.rs")
        new.unlink()
        git(root, "mv", "src/right.rs", "src/renamed.rs")
        (root / "src/lib.rs").write_text("mod left;\nmod renamed;\n")
        scan("Renamed Rust file", 3, (warning("renamed", 1, 18, "right"),))

        invalid = run(nagz, "--threads", "1", *FLAGS, "--base", "no-such-revision")
        require("invalid reference", (3, "", "nagz --base: git merge-base no-such-revision HEAD: "
                "fatal: Not a valid object name no-such-revision\n"),
                (invalid.returncode, invalid.stdout, invalid.stderr))
        other = run(scanner, "--compat=nagz", "--message-format=json", *FLAGS, "--base", "no-such-revision")
        require("Whippy rejects an invalid base", "failed", json.loads(other.stdout)["outcome"])
        require("Whippy creates no inspected build output", False, (root / "target").exists())

    return "\n".join([
        "# Changed diagnostics against nagz 0.1.0", "",
        "Run `python3 scripts/compare-nagz-base.py PATH_TO_NAGZ --check` with the",
        "[digest-pinned binary](nagz-inventory.md) and the release Whippy pair.", "",
        "These controls use an original Git package and explicit warning levels.",
        "Each Whippy column gives total diagnostics and matches against the release's",
        "base comparison. Matches require exact paths, line and column starts, lint",
        "names, severity and multiplicity.", "",
        "| Edit | Changed paths | nagz base | Whippy full | Whippy changed | Whippy base |",
        "| --- | ---: | ---: | ---: | ---: | ---: |", *rows, "",
        "Moving a warning within its function keeps the count unchanged. Increasing",
        "the count from one to two emits both current diagnostics. Changing the lint",
        "or function name creates a new count. The release also sees staged and",
        "untracked Rust files and counts a renamed file at its new path.", "",
        "Whippy's changed selection checks selected reachable files. Its base",
        "selection can check other files affected by the changes. The release",
        "observations above depend on warning counts per path, lint and named function.",
        f"An invalid base exits with status 3 in nagz and {other.returncode} in Whippy.", "",
    ])


if __name__ == "__main__":
    parser = argparse.ArgumentParser(description=__doc__)
    parser.add_argument("nagz", type=Path)
    parser.add_argument("--whippy", type=Path, default=Path("target/release/whippy"))
    parser.add_argument("--check", action="store_true")
    args = parser.parse_args()
    report = compare(args.nagz.resolve(strict=True), args.whippy.resolve(strict=True))
    if args.check:
        require("recorded base comparison", OUTPUT.read_text(), report)
        print("Verified nagz base comparison.")
    else:
        print(report, end="")
