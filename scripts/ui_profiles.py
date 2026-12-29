"""Run independent selected UI profiles after one verified workspace setup."""
from collections import Counter
from dataclasses import dataclass
from enum import Enum
import json
import os
from pathlib import Path
import subprocess
import tempfile
import time
from typing import Callable, Iterator

from oracle import observations
from ui_workspace import check_output


class Profile(Enum):
    NATIVE = "native"
    CLIPPY = "clippy"


@dataclass(frozen=True)
class Scan:
    status: int
    stdout: bytes


@dataclass(frozen=True)
class ProfileRun:
    normal: Scan
    denied: Scan | None


def run_profiles(
    workspace: Path,
    profiles: tuple[Profile, ...],
    prepare: Callable[[Path], None],
    scan: Callable[[Path, Profile, bool], Scan],
) -> Iterator[tuple[Profile, ProfileRun]]:
    if any(not isinstance(profile, Profile) for profile in profiles):
        raise ValueError("unknown UI profile")
    if not profiles or len(set(profiles)) != len(profiles):
        raise ValueError("expected a nonempty set of distinct UI profiles")
    prepare(workspace)
    for profile in profiles:
        normal = scan(workspace, profile, False)
        denied = None
        if profile is Profile.CLIPPY:
            denied = scan(workspace, profile, True)
            verify_denied(normal, denied)
        yield profile, ProfileRun(normal, denied)


def scan_workspace(
    workspace: Path,
    profile: Profile,
    denied: bool,
    output_parent: Path | None = Path("scratch"),
) -> Scan:
    with tempfile.TemporaryDirectory(dir=output_parent) as output:
        start = time.time_ns()
        flags = ["--compat=clippy"] if profile is Profile.CLIPPY else []
        if denied:
            if profile is not Profile.CLIPPY:
                raise ValueError("denied scan requires the Clippy profile")
            flags.append("-Dwarnings")
        run = subprocess.run(
            ["target/release/whippy", workspace, "--message-format=json", *flags],
            env=dict(os.environ, CARGO_TARGET_DIR=str(Path(output).resolve())),
            stdout=subprocess.PIPE,
            check=False,
        )
        check_output(workspace, Path(output), start)
    return Scan(run.returncode, run.stdout)


def verify_denied(normal: Scan, denied: Scan) -> None:
    report = json.loads(normal.stdout)
    strict = json.loads(denied.stdout)
    diagnostics = strict["diagnostics"]
    if denied.status != 1 or not diagnostics or any(
        diagnostic["severity"] != "error"
        for diagnostic in diagnostics
        if diagnostic.get("code", "").startswith("clippy::")
    ):
        raise ValueError(("expected all Clippy sites at error level", denied.status))
    if Counter(observations(strict)) != Counter(observations(report)):
        raise ValueError("denied warnings changed diagnostic sites")
