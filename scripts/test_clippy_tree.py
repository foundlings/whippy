import io
import json
from pathlib import Path
import tarfile
import tempfile
import unittest

from clippy_tree import (INDEX, PIN, PREFIX, Entry, blob, decode, from_api, selected,
                         tree_id, unpack, verify)


class CompleteTree(unittest.TestCase):
    def test_every_pinned_entry_and_each_selected_hash(self):
        entries = decode(INDEX.read_text())
        self.assertEqual(tree_id(entries), PIN)
        self.assertEqual(len(entries), 3701)
        self.assertEqual(sum(name.endswith(".fixed") for name in entries), 682)
        self.assertEqual(sum(name.endswith(".stderr") for name in entries), 1263)
        self.assertEqual(sum(row.mode == "100755" for row in entries.values()), 3)
        known = "ui/unwrap_expect_used.rs"
        digest = entries[known].oid
        self.assertEqual(selected(json.dumps({known: digest}), entries), {known: digest})
        for text in (json.dumps({known: "f" * 40}), '{"other.rs":"missing"}',
                     f'{{"{known}":"{digest}","{known}":"{digest}"}}'):
            with self.subTest(text=text), self.assertRaises(ValueError):
                selected(text, entries)

    def test_incomplete_duplicate_changed_retyped_or_relocated_index(self):
        raw = INDEX.read_text()
        first, rest = raw.split("\n", 1)
        mode, sha, path = first.split(" ", 2)
        for variant in (rest, first + "\n" + raw, raw.replace(sha, "0" * 40, 1),
                        raw.replace(mode, "100755" if mode == "100644" else "100644", 1),
                        raw.replace(mode, "120000", 1), raw.replace(path, "new.rs", 1)):
            with self.assertRaises(ValueError):
                decode(variant)
        for key in ("/ui/file.rs", "../x", "a/../b", "./file", "dir//file",
                    "bad\\file", ".git/HEAD", "row\twithtab", "name/"):
            with self.subTest(path=key), self.assertRaisesRegex(ValueError, "path"):
                decode(raw.replace(path, key, 1))
        for response in [{"truncated": True, "sha": PIN, "tree": []},
                         {"truncated": False, "sha": "0" * 40, "tree": []}]:
            with self.assertRaises(ValueError):
                from_api(response)

    def test_archive_copies_only_validated_test_blobs(self):
        entries = {"ui/example.rs": Entry("100644", blob(b"hello"))}

        def load(directory, rows):
            archive = io.BytesIO()
            with tarfile.open(fileobj=archive, mode="w:gz") as tar:
                for name, kind, text in rows:
                    info = tarfile.TarInfo(PREFIX + name)
                    info.type = kind
                    info.size = len(text)
                    tar.addfile(info, io.BytesIO(text))
            archive.seek(0)
            unpack(archive, entries, directory)

        valid = ("ui/example.rs", tarfile.REGTYPE, b"hello")
        with tempfile.TemporaryDirectory() as temp:
            path = Path(temp) / "suite"
            load(path, [valid])
            verify(path, entries)
            target = path / valid[0]
            target.write_bytes(b"changed")
            with self.assertRaises(ValueError):
                verify(path, entries)
            target.unlink()
            target.symlink_to(Path(temp) / "absent")
            with self.assertRaises(ValueError):
                verify(path, entries)

        for rows in ([], [valid, valid], [(valid[0], tarfile.SYMTYPE, b"")],
                     [("../outside", tarfile.REGTYPE, b"hello")],
                     [(valid[0], tarfile.REGTYPE, b"wrong")]):
            with self.subTest(rows=rows), tempfile.TemporaryDirectory() as temp:
                path = Path(temp) / "suite"
                with self.assertRaises(ValueError):
                    load(path, rows)
                self.assertFalse(path.exists())
                self.assertFalse((path.parent / "outside").exists())
