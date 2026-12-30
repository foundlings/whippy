"""Check scan-cache reuse and invalidation with small offline Rust workspaces."""
import argparse
import json
import os
from pathlib import Path
import shutil
import subprocess

from replay_directory import replay_directory

ROOT = Path.cwd()


def require(condition, message):
    if not condition:
        raise ValueError(message)


def make_package(directory, name, source):
    (directory / "src").mkdir(parents=True, exist_ok=True)
    (directory / "Cargo.toml").write_text(
        f'[package]\nname="{name}"\nversion="0.1.0"\nedition="2024"\n'
    )
    (directory / "src/lib.rs").write_text(source)


def lock_workspace(directory):
    process = subprocess.run(
        ["cargo", "generate-lockfile", "--offline"],
        cwd=directory,
        stdout=subprocess.PIPE,
        stderr=subprocess.PIPE,
        check=False,
    )
    require(
        process.returncode == 0,
        f"cannot lock synthetic workspace {directory}: {process.stderr.decode(errors='replace')}",
    )


def scan(workspace, cache, label, changes=None, cached=True):
    artifacts = workspace.parent
    environment = dict(
        os.environ,
        CARGO_NET_OFFLINE="true",
        RAYON_NUM_THREADS="4",
        WHIPPY_CACHE_DIR=str(cache) if cached else "",
        WHIPPY_TRACE="1",
    )
    if changes:
        environment.update(changes)
    process = subprocess.run(
        [str(artifacts / "whippy"), str(workspace), "--message-format=json"],
        cwd=ROOT,
        env=environment,
        stdout=subprocess.PIPE,
        stderr=subprocess.PIPE,
        check=False,
    )
    trace = process.stderr.decode(errors="replace")
    try:
        report = json.loads(process.stdout)
    except json.JSONDecodeError as error:
        raise ValueError(f"{label}: scanner did not return JSON: {trace}") from error
    require(process.returncode in (0, 1, 3), f"{label}: scanner failed: {trace}")
    (artifacts / f"{label}.json").write_bytes(process.stdout)
    (artifacts / f"{label}.stderr").write_text(trace)
    return report, trace


def warm_pair(workspace, cache, name, changes=None):
    cold, cold_trace = scan(workspace, cache, f"{name}-cold", changes)
    warm, warm_trace = scan(workspace, cache, f"{name}-warm", changes)
    require("semantic cache hit" not in cold_trace, f"{name}: cold run reused answers")
    require("semantic cache hit" in warm_trace, f"{name}: warm run did not reuse answers")
    require(cold == warm, f"{name}: identical cold and warm reports differ")
    return cold


def changed_pair(workspace, cache, name, changes=None):
    edited, trace = scan(workspace, cache, f"{name}-cached", changes)
    fresh, _ = scan(workspace, cache, f"{name}-disabled", changes, cached=False)
    require("semantic cache hit" not in trace, f"{name}: changed input reused semantic answers")
    require(edited == fresh, f"{name}: cached and cache-disabled reports differ")
    return edited


def option_source():
    return "#![deny(clippy::unwrap_used)]\npub fn read(value: Option<u8>) -> u8 { value.unwrap() }\n"


def simple_workspace(directory, name="matrix-control"):
    directory.mkdir(parents=True)
    (directory / "Cargo.toml").write_text(
        f'[workspace]\n[package]\nname="{name}"\nversion="0.1.0"\nedition="2024"\n'
    )
    (directory / "src").mkdir()
    (directory / "src/lib.rs").write_text(option_source())
    lock_workspace(directory)


def check_tool_identity(artifacts):
    project = artifacts / "tool-project"
    simple_workspace(project, "tool_identity")
    cache = artifacts / "tool-cache"
    baseline = warm_pair(project, cache, "tool")
    with (artifacts / "whippy-worker").open("ab") as binary:
        binary.write(b"\nwhippy-cache-matrix-identity\n")
    changed = changed_pair(project, cache, "tool-identity-changed")
    shutil.copy2(ROOT / "target/release/whippy-worker", artifacts / "whippy-worker")
    require(changed == baseline, "tool identity: report changed after an inert binary append")
    print("tool identity: reused identical answers, recomputed for a changed worker")


def check_environment(artifacts):
    project = artifacts / "environment-project"
    simple_workspace(project, "environment_control")
    cache = artifacts / "environment-cache"
    before = {"WHIPPY_MATRIX_CONTEXT": "before"}
    baseline = warm_pair(project, cache, "environment", before)
    changed = changed_pair(
        project, cache, "environment-changed", {"WHIPPY_MATRIX_CONTEXT": "after"}
    )
    require(changed == baseline, "environment: a cache-context change altered the report")
    print("environment: changed context recomputed and matched a cache-disabled scan")


def check_unsupported_glob(artifacts):
    project = artifacts / "glob-project"
    project.mkdir()
    (project / "Cargo.toml").write_text(
        '[workspace]\nmembers=["packages/first/nested"]\n'
        'exclude=["packages/second/nested"]\nresolver="3"\n'
    )
    first = project / "packages/first/nested"
    make_package(first, "glob_first", "#![deny(clippy::unwrap_used)]\n"
                 "pub fn read() -> u8 { glob_second::get().unwrap() }\n")
    (first / "Cargo.toml").write_text(
        '[package]\nname="glob_first"\nversion="0.1.0"\nedition="2024"\n'
        '[dependencies]\nglob_second={path="../../second/nested"}\n'
    )
    make_package(project / "packages/second/nested", "glob_second", "pub fn get() -> Option<u8> { Some(1) }\n")
    lock_workspace(project)
    cache = artifacts / "glob-cache"
    trace = artifacts / "cargo.log"
    proxy = artifacts / "cargo"
    proxy.write_text('#!/bin/sh\nprintf "%s\\n" "$*" >> "$TRACE"\nexec "$REAL_CARGO" "$@"\n')
    proxy.chmod(0o700)
    env = dict(CARGO=str(proxy), REAL_CARGO=shutil.which("cargo"), TRACE=str(trace))
    baseline = warm_pair(project, cache, "glob", env)
    require(baseline["scope"]["members"] == 1, "glob: unexpected initial membership")
    require(any(item["code"] == "clippy::unwrap_used" for item in baseline["diagnostics"]),
            "glob: unresolved provider")
    (project / "Cargo.toml").write_text(
        '[workspace]\nmembers=["packages/*/nested"]\nresolver="3"\n'
    )
    changed = changed_pair(project, cache, "glob-pattern-changed", env)
    require(changed["scope"]["members"] == 2, "glob: new matching member was not discovered")
    trace.write_text("")
    repeated, _ = scan(project, cache, "glob-repeated", env)
    require(changed == repeated, "glob: repeated scan changed")
    require(any("metadata" in line and "--locked" in line and "--filter-platform" in line
                for line in trace.read_text().splitlines()), "glob: cached an unsupported pattern")
    print("unsupported glob: membership was recomputed after a matching pattern change")


def check_implicit_target(artifacts):
    project = artifacts / "target-project"
    simple_workspace(project, "target_control")
    cache = artifacts / "target-cache"
    baseline = warm_pair(project, cache, "target")
    (project / "src/main.rs").write_text(option_source())
    changed = changed_pair(project, cache, "implicit-target-added")
    require(
        changed["scope"]["units"] > baseline["scope"]["units"],
        "implicit target: adding src/main.rs did not change target membership",
    )
    print("implicit target: target membership changed and matched a fresh scan")


def check_dependency_source(artifacts):
    project = artifacts / "dependency-project"
    project.mkdir()
    (project / "Cargo.toml").write_text('[workspace]\nmembers=["app"]\nresolver="3"\n')
    app = project / "app"
    make_package(
        app,
        "matrix_app",
        "#![deny(clippy::unwrap_used)]\npub fn read() -> u8 { provider::get().unwrap() }\n",
    )
    (app / "Cargo.toml").write_text(
        '[package]\nname="matrix_app"\nversion="0.1.0"\nedition="2024"\n'
        '[dependencies]\nprovider={path="../provider"}\n'
    )
    provider = project / "provider"
    make_package(provider, "provider", "pub fn get() -> Option<u8> { Some(1) }\n")
    lock_workspace(project)
    cache = artifacts / "dependency-cache"
    baseline = warm_pair(project, cache, "dependency")
    require(
        any(item["code"] == "clippy::unwrap_used" for item in baseline["diagnostics"]),
        "dependency: initial provider type did not trigger unwrap positive control",
    )
    (provider / "src/lib.rs").write_text(
        "pub struct Custom;\n"
        "impl Custom { pub fn unwrap(self) -> u8 { 2 } }\n"
        "pub fn get() -> Custom { Custom }\n"
    )
    changed = changed_pair(project, cache, "dependency-source-edited")
    require(
        not any(item["code"] == "clippy::unwrap_used" for item in changed["diagnostics"]),
        "dependency: edited provider did not quiet the unwrap positive control",
    )
    print("dependency source: changed diagnostic and matched a fresh cache-disabled scan")


def run_checks(artifacts):
    for binary in (artifacts / "whippy", artifacts / "whippy-worker"):
        shutil.copy2(ROOT / "target/release" / binary.name, binary)
        require(binary.is_file(), f"missing binary {binary}")
    check_tool_identity(artifacts)
    check_environment(artifacts)
    check_unsupported_glob(artifacts)
    check_implicit_target(artifacts)
    check_dependency_source(artifacts)
    print("cache validity matrix passed")


def main(argv=None):
    parser = argparse.ArgumentParser(description=__doc__)
    parser.add_argument("--keep-replay", action="store_true",
                        help="print and retain the temporary project and cache")
    args = parser.parse_args(argv)
    with replay_directory("cache-matrix.", keep=args.keep_replay) as directory:
        run_checks(directory.resolve())


if __name__ == "__main__":
    main()
