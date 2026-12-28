"""Verify the selected Clippy inputs against a complete, pinned Git tree."""
from collections import defaultdict
import hashlib
import json
from pathlib import Path
import re
import tarfile
import tempfile
from typing import NamedTuple

REVISION = "0ef1bc386059596dada8fb65b50425aab2ea637a"
PIN = "f000020be5b8b2c7531889d6ddf3d0807440dff1"
PREFIX = f"rust-{REVISION}/src/tools/clippy/tests/"
ROOT = Path("corpus/clippy")
INDEX = ROOT / "tests.tree"
CACHE = Path("scratch") / f"clippy-{PIN}"


class Entry(NamedTuple):
    mode: str
    oid: str


def object_id(kind, data):
    return hashlib.sha1(f"{kind} {len(data)}\0".encode() + data).hexdigest()


def blob(data):
    return object_id("blob", data)


def check_path(name):
    if (not name.isascii() or not name.isprintable() or "\\" in name or ":" in name
            or any(part.lower() in {"", ".", "..", ".git", ".jj"} for part in name.split("/"))):
        raise ValueError(f"invalid Clippy path {name!r}")


def tree_id(entries):
    # Directory entries sort as if their names had a trailing slash.
    folders = defaultdict(dict)
    for name, entry in entries.items():
        check_path(name)
        if entry.mode not in {"100644", "100755"} or not re.fullmatch("[a-f0-9]{40}", entry.oid):
            raise ValueError(f"invalid blob {name}")
        directory, _, base = name.rpartition("/")
        folders[directory][base] = entry
        while directory:
            if directory in entries:
                raise ValueError(f"ambiguous path {directory}")
            directory = directory.rpartition("/")[0]
            folders.setdefault(directory, {})
    if not folders:
        raise ValueError("missing test inputs")
    for name in sorted(folders, reverse=True):
        data = bytearray()
        for leaf, (mode, oid) in sorted(folders[name].items(),
                                        key=lambda row: row[0] + ("/" if row[1].mode == "40000" else "")):
            data.extend(f"{mode} {leaf}\0".encode())
            data.extend(bytes.fromhex(oid))
        digest = object_id("tree", data)
        if not name:
            return digest
        directory, _, base = name.rpartition("/")
        folders[directory][base] = Entry("40000", digest)
    raise ValueError("missing root")


def decode(raw):
    entries = {}
    for line in raw.splitlines():
        mode, oid, name = line.split(" ", 2)
        if name in entries:
            raise ValueError(f"duplicate path {name}")
        entries[name] = Entry(mode, oid)
    if tree_id(entries) != PIN:
        raise ValueError("Clippy tests tree differs from the release")
    return entries


def from_api(response):
    if response["truncated"] is not False or response["sha"] != PIN:
        raise ValueError("expected the complete pinned Clippy tests tree")
    rows = []
    for item in response["tree"]:
        check_path(item["path"])
        if item["type"] == "blob":
            rows.append((item["path"], item["mode"], item["sha"]))
        elif item["type"] != "tree":
            raise ValueError(f"unexpected Git object {item['path']}")
    text = "".join(f"{mode} {oid} {name}\n" for name, mode, oid in sorted(rows))
    decode(text)
    return text


def selected(raw, entries):
    def unique(pairs):
        result = {}
        for name, oid in pairs:
            if name in result or name not in entries or entries[name].oid != oid:
                raise ValueError(f"unverified selected Clippy blob {name}")
            result[name] = oid
        return result

    data = json.loads(raw, object_pairs_hook=unique)
    if not isinstance(data, dict) or not data:
        raise ValueError("empty or invalid selected manifest")
    return data


def verify(directory, entries):
    if not directory.is_dir() or directory.is_symlink():
        raise ValueError(f"expected local Clippy suite {directory}")
    seen = set()
    for file in directory.rglob("*"):
        name = file.relative_to(directory).as_posix()
        if file.is_symlink():
            raise ValueError(f"unexpected link {name}")
        if file.is_dir():
            continue
        if name not in entries or not file.is_file() or blob(file.read_bytes()) != entries[name].oid:
            raise ValueError(f"unverified file {name}")
        seen.add(name)
    if seen != entries.keys():
        raise ValueError(f"missing {len(entries) - len(seen)} test inputs")


def unpack(source, entries, directory):
    """Stage ordinary files only. Never restore executable permissions."""
    if directory.is_symlink() or directory.exists():
        raise ValueError(f"destination already exists {directory}")
    with tempfile.TemporaryDirectory(dir=directory.parent) as temp:
        staged = Path(temp) / "tests"
        staged.mkdir()
        seen = set()
        with tarfile.open(fileobj=source, mode="r|gz") as archive:
            for member in archive:
                if not member.name.startswith(PREFIX) or member.isdir():
                    continue
                name = member.name.removeprefix(PREFIX)
                check_path(name)
                if name not in entries or name in seen or not member.isfile():
                    raise ValueError(f"unexpected archive path {name}")
                mode = "100755" if member.mode & 0o111 else "100644"
                if entries[name].mode != mode or not 0 <= member.size <= 4 * 1024 * 1024:
                    raise ValueError(f"unexpected mode or size {name}")
                with archive.extractfile(member) as stream:
                    data = stream.read()
                if blob(data) != entries[name].oid:
                    raise ValueError(f"invalid contents {name}")
                target = staged / name
                target.parent.mkdir(parents=True, exist_ok=True)
                with target.open("xb") as file:
                    file.write(data)
                seen.add(name)
        verify(staged, entries)
        staged.rename(directory)
