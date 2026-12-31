"""Compare handwritten async I/O amount controls with pinned Clippy and Whippy."""
from collections import Counter
import json
import os
import subprocess
from pathlib import Path
import shutil
from tempfile import TemporaryDirectory

from nagz_differential import Finding
from rule_controls import BINARY, check, driver, edits, locations, require

NAME = "clippy::unused_io_amount"
NAMES = {NAME}
SOURCE_PATH = Path("corpus/typed/async_io_amount.rs")
MANIFEST_PATH = Path("corpus/control/async-io-Cargo.toml")
LOCK_PATH = Path("corpus/control/async-io-Cargo.lock")
POSITIVE_ANCHORS = (
    ("fn futures_awaited_write", 'w.write(b"futures awaited write")'),
    ("fn futures_awaited_read", "r.read(&mut buf).await.unwrap();"),
    ("fn futures_unawaited_write", 'w.write(b"futures unawaited write")'),
    ("fn futures_async_closure", 'w.write(b"futures try write")'),
    ("fn futures_or_read", 'r.read(&mut buf).await.or(Err(io::Error::new'),
    ("fn tokio_awaited_write", 'w.write(b"tokio awaited write")'),
    ("fn tokio_awaited_read", "r.read(&mut buf).await.unwrap();"),
)
CONSUME_ANCHOR = 'w.write(b"futures awaited write").await.unwrap();'
UNANSWERED_GAP = (
    "stored futures awaited later, indirect calls, macro expansions and suggestions "
    "remain outside this written direct-call control"
)


def artifacts(work):
    """Build only the two oracle dependencies and a blank driver stub."""
    supplied = os.environ.get("WHIPPY_ASYNC_IO_RLIB_DIR")
    if supplied:
        directory = Path(supplied).resolve()
    else:
        stub = work / "oracle"
        stub.mkdir()
        shutil.copyfile(MANIFEST_PATH, stub / "Cargo.toml")
        shutil.copyfile(LOCK_PATH, stub / "Cargo.lock")
        (stub / "src").mkdir()
        (stub / "src/main.rs").write_text("use futures as _; use tokio as _; fn main() {}\n")
        target = Path(os.environ.get("CARGO_TARGET_DIR", "target")).resolve()
        result = subprocess.run(
            ["cargo", "build", "--offline", "--locked", "--manifest-path",
             str(stub / "Cargo.toml"), "--target-dir", str(target), "--message-format=json"],
            check=True, stdout=subprocess.PIPE, text=True, timeout=300,
            env=dict(os.environ, CARGO_BUILD_JOBS="4"),
        )
        directory = work / "externs"
        directory.mkdir()
        for line in result.stdout.splitlines():
            artifact = json.loads(line)
            if artifact["reason"] != "compiler-artifact":
                continue
            for name in artifact["filenames"]:
                path = Path(name).resolve()
                if path.suffix in {".rlib", ".dylib", ".so", ".dll"}:
                    path.relative_to(target)
                    (directory / path.name).symlink_to(path)
    futures = sorted(directory.glob("libfutures-*.rlib"))
    tokio = sorted(directory.glob("libtokio-*.rlib"))
    if len(futures) != 1 or len(tokio) != 1:
        raise ValueError("expected one staged futures and tokio rlib")
    return directory, (f"futures={futures[0]}", f"tokio={tokio[0]}")


def starts(source, level, anchors=POSITIVE_ANCHORS):
    result = Counter()
    for owner, expression in anchors:
        offset = source.index(expression, source.index(owner))
        line = source.count("\n", 0, offset) + 1
        column = offset - source.rfind("\n", 0, offset)
        result[Finding(NAME, "main.rs", line, column, level)] += 1
    return result


def require_driver(directory, source, externs, dependency_dir, level, anchors=POSITIVE_ANCHORS):
    observed = driver(directory, source, NAMES, externs=externs,
                      options=("-L", f"dependency={dependency_dir}"))
    require("pinned primary starts, levels and multiplicity",
            starts(source, level, anchors), locations(observed))
    return observed


def require_amount_unresolved(report, source, call):
    offset = source.index(call)
    start = len(source[:offset].encode("utf-8"))
    span = {"start": start, "end": start + len(call.encode("utf-8"))}
    facts = report.get("evidence", {}).get("main.rs", [])
    matches = [
        fact for fact in facts
        if fact.get("ask", {}).get("span") == span
        and fact.get("ask", {}).get("want") == {"file_io": "amount"}
    ]
    expected = {"unavailable": "unresolved"}
    if len(matches) != 1 or matches[0].get("answer") != expected:
        raise ValueError(("FileIo::Amount unresolved fact", span, matches))


def setup_project(parent):
    root = parent / "whippy-ui-scan"
    root.mkdir()
    shutil.copyfile(MANIFEST_PATH, root / "Cargo.toml")
    shutil.copyfile(LOCK_PATH, root / "Cargo.lock")
    manifest = root / "Cargo.toml"
    manifest.write_text(manifest.read_text() +
                        '\n[[bin]]\nname = "whippy-ui-scan"\n'
                        'path = "main.rs"\ntest = false\n')
    return root


def main():
    source = SOURCE_PATH.read_text()
    edited = source.replace(
        CONSUME_ANCHOR,
        'let amount = w.write(b"futures awaited write").await.unwrap();\n'
        "    std::hint::black_box(amount);",
        1,
    )
    if edited == source:
        raise ValueError("consume edit did not change the source")
    denied = source.replace("#![warn(clippy::unused_io_amount)]",
                            "#![deny(clippy::unused_io_amount)]", 1)
    if denied == source:
        raise ValueError("deny control did not change the source")

    with TemporaryDirectory(dir="scratch") as temporary:
        work = Path(temporary).resolve()
        rlib_dir, externs = artifacts(work)
        project = setup_project(work)
        pinned = require_driver(work, source, externs, rlib_dir, "warning")
        pinned_denied = require_driver(work, denied, externs, rlib_dir, "error")
        edited_anchors = POSITIVE_ANCHORS[1:]
        pinned_edited = require_driver(work, edited, externs, rlib_dir,
                                       "warning", edited_anchors)

        for clippy_profile in (False, True):
            unresolved_source = """#![allow(dead_code)]
async fn unresolved_known_receiver() {
    let mut value = 1u8;
    value.write(b"no such method").await.unwrap();
}
fn main() {}
"""
            unresolved = check(
                project, unresolved_source, NAMES, Counter(), clippy=clippy_profile,
                options=("--evidence",),
            )
            require_amount_unresolved(
                unresolved, unresolved_source, 'value.write(b"no such method")'
            )
            before = check(project, source, NAMES, pinned, clippy=clippy_profile)
            check(project, denied, NAMES, pinned_denied, clippy=clippy_profile)
            after = check(project, edited, NAMES, pinned_edited, clippy=clippy_profile)
            edits(project, (source, before), (edited, after), clippy=clippy_profile)

    if not BINARY.is_file():
        raise ValueError("Whippy release binary is unavailable")
    print("Seven original positives and the quiet controls matched at warn and deny.")
    print(f"Remaining gap: {UNANSWERED_GAP}.")


if __name__ == "__main__":
    main()
