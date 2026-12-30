"""Capture a stable scanner and sibling worker for a live corpus replay."""
from contextlib import contextmanager
from hashlib import file_digest
import os
from pathlib import Path
from shutil import copy2
import stat
from tempfile import TemporaryDirectory


def executable_identity(path):
    try:
        info = path.stat()
    except FileNotFoundError as error:
        raise ValueError(f"missing replay executable {path}") from error
    if not stat.S_ISREG(info.st_mode) or not os.access(path, os.X_OK):
        raise ValueError(f"invalid replay executable {path}")
    return info.st_dev, info.st_ino, info.st_size, info.st_mode, info.st_mtime_ns, info.st_ctime_ns


@contextmanager
def scanner_pair(scanner, parent):
    sources = (scanner, scanner.with_name("whippy-worker"))
    identities = {source: executable_identity(source) for source in sources}
    with TemporaryDirectory(prefix="binaries.", dir=parent) as directory:
        target = Path(directory).resolve()
        digests = {}
        for source in sources:
            snapshot = target / source.name
            try:
                copy2(source, snapshot)
            except FileNotFoundError as error:
                raise ValueError(f"changed replay executable {source}") from error
            with snapshot.open("rb") as stream:
                digests[source.name] = file_digest(stream, "sha256").hexdigest()
        for source, original in identities.items():
            if executable_identity(source) != original:
                raise ValueError(f"changed replay executable {source}")
        yield target / scanner.name, digests


def require_worker(report):
    if any(gap["kind"] == "worker_missing" for gap in report["configuration_gaps"]):
        raise ValueError("pinned corpus replay could not start its captured worker")
