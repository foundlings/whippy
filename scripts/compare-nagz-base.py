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

from edit_observations import response
from nagz_differential import Finding, check_binary, parse_whippy, require

OUTPUT = Path("docs/nagz-base.md")
FLAGS = ("-W", "clippy::print_stdout", "-W", "clippy::print_stderr")
SUMMARY = re.compile(
    r"base=([0-9a-f]{40}) changed=(\d+) base_files=(\d+) head_files=(\d+) "
    r"cache_hits=(\d+) added=(\d+) threads=1 total_ms=\d+\n"
)
DIAGNOSTIC = re.compile(
    r"(warning|error): ([^\n]+)\n  --> (src/[a-z]+\.rs):(\d+):(\d+)\n"
    r"  = note: `(clippy::[a-z_]+)`: (\d+) in `([a-zA-Z][a-zA-Z0-9_: ]*)`, (\d+) at the base\n\n"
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


def warning(file, line, column, owner, current=1, previous=0, *, stderr=False, severity="warning"):
    stream = "stderr" if stderr else "stdout"
    macro = "eprintln" if stderr else "println"
    return Delta(Finding(f"clippy::print_{stream}", f"src/{file}.rs", line, column, severity),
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


def verify_served(scanner, root, env, source, original, edited):
    arguments = [scanner, "--compat=nagz", "--message-format=json", *FLAGS, "--base", "HEAD"]
    def clean(content):
        source.write_text(content)
        result = subprocess.run(arguments, cwd=root, env=env, text=True,
                                capture_output=True, timeout=180)
        parse_whippy(result.returncode, result.stdout, profile=True)
        return json.loads(result.stdout)

    original_report, edited_report = clean(original), clean(edited)
    expected = zip((original, edited, original),
                   (original_report, edited_report, original_report), strict=True)
    with subprocess.Popen([*arguments, "--serve"], cwd=root, env=env,
                          stdin=subprocess.PIPE, stdout=subprocess.PIPE) as child:
        try:
            for content, report in expected:
                source.write_text(content)
                child.stdin.write(b"scan\n")
                child.stdin.flush()
                require("served compatible base report", report, json.loads(response(child.stdout, 180)))
            child.stdin.close()
            require("served compatible base exit", 0, child.wait(timeout=180))
            require("served stdout is fully framed", b"", child.stdout.read())
        finally:
            if child.poll() is None:
                child.kill()
                child.wait()


def compare(nagz, scanner, compatible=False):
    check_binary(nagz)
    with tempfile.TemporaryDirectory(dir="scratch") as directory:
        root = Path(directory).resolve()
        commit = prepare(root)
        env = dict(os.environ, WHIPPY_CACHE_DIR="", CARGO_NET_OFFLINE="true")

        def run(binary, *args):
            return subprocess.run([binary, *args], cwd=root, env=env,
                                  capture_output=True, text=True, timeout=180)

        rows = []

        def scan(label, changed, expected, *, flags=FLAGS, revision="HEAD"):
            result = run(nagz, "--threads", "1", *flags, "--base", revision)
            change_count, delta = parse_base(result, commit)
            require(f"{label} changed paths", changed, change_count)
            require(f"{label} pinned release diagnostics", Counter(expected), delta)
            reference = Counter({row.finding: count for row, count in delta.items()})
            counts = []
            for selection in ((), ("--changed", revision), ("--base", revision)):
                actual = run(scanner, "--compat=nagz", "--message-format=json", *flags, *selection)
                observed = parse_whippy(actual.returncode, actual.stdout, profile=True)
                if compatible and selection == ("--base", revision):
                    report = json.loads(actual.stdout)
                    scope = report["scope"]
                    difference = report["comparison"]
                    require(f"{label} compatible selection",
                            (commit, changed, "diagnostic_counts"),
                            (difference["commit"], difference["changed_paths"], difference["strategy"]))
                    require(f"{label} changed scan stays file-bounded", True,
                            0 <= scope["parsed_visits"] <= changed and scope["units"] == 0)
                    require(f"{label} compatible exit", result.returncode, actual.returncode)
                    require(f"{label} compatible diagnostics", reference, observed)
                    details = report.get("diagnostic_counts", [])
                    expected_counts = {(row.finding.path, row.finding.lint, row.owner, row.current, row.previous)
                                       for row in delta}
                    require(f"{label} typed count groups", expected_counts, {
                        (row["path"], row["lint"], row["owner"], row["current"], row["previous"])
                        for row in details
                    })
                    require(f"{label} count group multiplicity", len(expected_counts), len(details))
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

        if compatible:
            git(root, "reset", "-q", "--hard", commit)
            right = root / "src/right.rs"
            right.write_text(
                'mod a { pub fn read() {} }\nmod b { pub fn read() { println!("b"); } }\n'
            )
            scan("Inline module owner", 1, (warning("right", 2, 25, "b::read"),))
            right.write_text(
                'pub struct A;\npub struct B;\nimpl A { pub fn read() {} }\n'
                '#[deny(clippy::print_stdout)]\nimpl B { pub fn read() { println!("b"); } }\n'
            )
            scan("Denied inherent method", 1,
                 (warning("right", 5, 26, "impl B::read", severity="error"),))
            right.write_text(
                'macro_rules! println { ($value:expr) => { drop($value) }; }\n'
                'pub fn exposed() { println!(1); std::println!("real"); }\n'
            )
            scan("Shadowed macro", 1, (warning("right", 2, 33, "exposed"),))
            right.write_text(RIGHT)

            verify_served(scanner, root, env, left, LEFT,
                          'pub fn left() { println!("first"); println!("second"); }\n')
            left.write_text('\npub fn left() { println!("edited"); }\n')
            for selection, expected_native in (
                ("--changed", (Finding("clippy::print_stdout", "src/left.rs", 2, 17, "warning"),)),
                ("--base", (Finding("clippy::print_stdout", "src/left.rs", 2, 17, "warning"),
                            Finding("clippy::print_stdout", "src/right.rs", 1, 18, "warning"))),
            ):
                native = run(scanner, "--message-format=json", *FLAGS, selection, "HEAD")
                require("native selection", Counter(expected_native),
                        parse_whippy(native.returncode, native.stdout))
            left.write_text(LEFT)
            manifest = root / "Cargo.toml"
            original_manifest = manifest.read_text()
            manifest.write_text(original_manifest + "# changed manifest policy input\n")
            fallback = run(scanner, "--compat=nagz", "--message-format=json", *FLAGS, "--base", "HEAD")
            require("unsupported comparisons have explicit coverage", True, any(
                gap["kind"] == "nagz_base_unsupported"
                for gap in json.loads(fallback.stdout)["configuration_gaps"]
            ))
            manifest.write_text(original_manifest)

            git(root, "switch", "-qc", "other")
            left.write_text("pub fn left() {}\n")
            git(root, "add", "src/left.rs")
            git(root, "-c", "user.name=Fixture", "-c", "user.email=fixture@example.invalid",
                "-c", "commit.gpgsign=false", "commit", "-qm", "other")
            git(root, "switch", "-qc", "feature", commit)
            right.write_text(RIGHT + "\n")
            git(root, "add", "src/right.rs")
            git(root, "-c", "user.name=Fixture", "-c", "user.email=fixture@example.invalid",
                "-c", "commit.gpgsign=false", "commit", "-qm", "feature")
            scan("Divergent base", 1, (), revision="other")
            prior = git(root, "status", "--porcelain")
            scan("Repeat divergent base", 1, (), revision="other")
            require("unchanged Git status", prior, git(root, "status", "--porcelain"))

        invalid = run(nagz, "--threads", "1", *FLAGS, "--base", "no-such-revision")
        require("invalid reference", (3, "", "nagz --base: git merge-base no-such-revision HEAD: "
                "fatal: Not a valid object name no-such-revision\n"),
                (invalid.returncode, invalid.stdout, invalid.stderr))
        other = run(scanner, "--compat=nagz", "--message-format=json", *FLAGS, "--base", "no-such-revision")
        require("Whippy rejects an invalid base", "failed", json.loads(other.stdout)["outcome"])
        if compatible:
            require("compatible invalid base exit", invalid.returncode, other.returncode)
        require("Whippy creates no inspected build output", False, (root / "target").exists())

    return "\n".join([
        "# Changed diagnostics against nagz 0.1.0", "",
        "Run `python3 scripts/compare-nagz-base.py PATH_TO_NAGZ --require-compat --check` with the",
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
        "Whippy's changed selection checks selected reachable files. In the nagz",
        "profile, base comparison counts written standard output macros by path, lint",
        "and named owner in the supported package shape. JSON reports put the",
        "counts for emitted groups in `diagnostic_counts`; they include the current",
        "and previous counts. Other base inputs retain affected-target analysis with",
        "a coverage gap. Native and Clippy base selection use affected-target analysis.",
        f"An invalid base exits with status 3 in nagz and {other.returncode} in Whippy.", "",
    ])


if __name__ == "__main__":
    parser = argparse.ArgumentParser(description=__doc__)
    parser.add_argument("nagz", type=Path)
    parser.add_argument("--whippy", type=Path, default=Path("target/release/whippy"))
    parser.add_argument("--check", action="store_true")
    parser.add_argument("--require-compat", action="store_true")
    args = parser.parse_args()
    report = compare(args.nagz.resolve(strict=True), args.whippy.resolve(strict=True), args.require_compat)
    if args.check:
        require("recorded base comparison", OUTPUT.read_text(), report)
        print("Verified nagz base comparison.")
    else:
        print(report, end="")
