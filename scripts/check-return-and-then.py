"""Compare original Clippy return_and_then controls and served reversals."""
from collections import Counter
import json
import os
from pathlib import Path
import subprocess
from tempfile import TemporaryDirectory

from nagz_differential import Finding, require
from rule_controls import check, edits, locations, package

LINT = "clippy::return_and_then"
NAMES = {LINT}
SOURCE = Path("corpus/clippy/ui/return_and_then.rs").read_text()


def selected(source):
    marker = "    #[expect(clippy::never_loop)]"
    if source.count(marker) != 1:
        raise ValueError("pinned break-control marker changed")
    return source.replace(
        marker,
        "    #[allow(clippy::return_and_then)]\n" + marker,
        1,
    )


def reference(folder, source):
    path = folder / "main.rs"
    path.write_text(source)
    process = subprocess.run(
        [
            "clippy-driver",
            "--edition=2024",
            "--emit=metadata",
            "--error-format=json",
            "--out-dir",
            folder,
            path,
        ],
        capture_output=True,
        text=True,
        timeout=180,
        env=dict(os.environ, CLIPPY_CONF_DIR=str(folder)),
    )
    findings = Counter()
    spans = Counter()
    for line in process.stderr.splitlines():
        message = json.loads(line)
        if (message.get("code") or {}).get("code") != LINT:
            continue
        primary, = (span for span in message["spans"] if span["is_primary"])
        site = Finding(
            LINT, "main.rs", primary["line_start"], primary["column_start"], message["level"]
        )
        findings[(site, message["message"])] += 1
        spans[
            (
                primary["line_start"],
                primary["column_start"],
                primary["column_end"],
                message["level"],
            )
        ] += 1
    expected_status = int(any(site.level == "error" for site, _ in findings))
    if process.returncode != expected_status:
        raise ValueError(("pinned driver status", process.returncode, expected_status))
    return findings, spans


def scan(root, source, expected, spans, clippy):
    report = check(root, source, NAMES, expected, messages=True, clippy=clippy)
    observed = Counter(
        (span["line"], span["column"], span["end_column"], diagnostic["severity"])
        for diagnostic in report["diagnostics"]
        if diagnostic["code"] == LINT
        for span in diagnostic["primary_spans"]
    )
    require("full pinned primary spans", spans, observed)
    return report


def main():
    before = selected(SOURCE)
    after = before.replace(
        "        opt.and_then(|n| test_opt_block(Some(n)))",
        "        { let result = opt.and_then(|n| test_opt_block(Some(n))); result }",
        1,
    )
    if after == before:
        raise ValueError("pinned repair site not found")

    for level, severity in (("warn", "warning"), ("deny", "error")):
        level_before = before.replace(
            "#![warn(clippy::return_and_then)]",
            f"#![{level}(clippy::return_and_then)]",
            1,
        )
        level_after = after.replace(
            "#![warn(clippy::return_and_then)]",
            f"#![{level}(clippy::return_and_then)]",
            1,
        )
        with TemporaryDirectory(dir="scratch") as temporary:
            folder = Path(temporary).resolve()
            root = package(folder)
            pinned, spans = reference(folder, level_before)
            edited_pinned, edited_spans = reference(folder, level_after)
            require(
                "14 indexed pinned return_and_then sites",
                14,
                sum(locations(pinned).values()),
            )
            require(
                "one-site pinned repair", 13, sum(locations(edited_pinned).values())
            )
            if any(site.level != severity for site in locations(pinned)):
                raise ValueError((level, locations(pinned)))
            for clippy in (False, True):
                original = scan(root, level_before, pinned, spans, clippy)
                repaired = scan(root, level_after, edited_pinned, edited_spans, clippy)
                edits(
                    root,
                    (level_before, original),
                    (level_after, repaired),
                    (level_before, original),
                    clippy=clippy,
                )
    print("14 pinned tail controls, both levels and both served profiles matched.")


if __name__ == "__main__":
    main()
