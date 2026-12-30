"""Regression controls for captured Whippy executable inputs."""
from hashlib import sha256
from pathlib import Path
from tempfile import TemporaryDirectory
import unittest
from unittest.mock import patch

import replay_binaries
from replay_binaries import scanner_pair


class ReplayBinaryTests(unittest.TestCase):
    def setUp(self):
        folder = TemporaryDirectory()
        self.addCleanup(folder.cleanup)
        self.root = Path(folder.name)
        self.scanner = self.root / "whippy"
        self.worker = self.root / "whippy-worker"
        self.scanner.write_bytes(b"scanner-v1")
        self.worker.write_bytes(b"worker-v1")
        for executable in (self.scanner, self.worker):
            executable.chmod(0o751)

    def test_capture_keeps_the_original_pair_after_a_rebuild(self):
        link = self.root / "selected"
        link.mkdir()
        for source in (self.scanner, self.worker):
            (link / source.name).symlink_to(source)
        with scanner_pair(link / self.scanner.name, self.root) as (scanner, digests):
            worker = scanner.with_name(self.worker.name)
            for source in (self.scanner, self.worker):
                replacement = source.with_suffix(".new")
                replacement.write_bytes(b"new build")
                replacement.chmod(0o755)
                replacement.replace(source)
            self.assertEqual(scanner.read_bytes(), b"scanner-v1")
            self.assertEqual(worker.read_bytes(), b"worker-v1")
            self.assertEqual(scanner.stat().st_mode & 0o777, 0o751)
            self.assertEqual(worker.stat().st_mode & 0o777, 0o751)
            self.assertEqual(digests, {
                "whippy": sha256(b"scanner-v1").hexdigest(),
                "whippy-worker": sha256(b"worker-v1").hexdigest(),
            })
        self.assertFalse(scanner.parent.exists())

    def test_missing_or_non_executable_worker_cannot_start_a_scan(self):
        self.worker.chmod(0o600)
        with self.assertRaisesRegex(ValueError, "whippy-worker"):
            with scanner_pair(self.scanner, self.root):
                self.fail("invalid pair released")
        self.worker.unlink()
        with self.assertRaisesRegex(ValueError, "whippy-worker"):
            with scanner_pair(self.scanner, self.root):
                self.fail("missing pair released")

    def test_replacement_during_capture_is_detected(self):
        real_copy = replay_binaries.copy2

        def replace_worker_after_copy(source, destination):
            real_copy(source, destination)
            if source == self.worker:
                replacement = self.worker.with_suffix(".new")
                replacement.write_bytes(b"worker-v2")
                replacement.chmod(0o751)
                replacement.replace(self.worker)

        with patch.object(replay_binaries, "copy2", side_effect=replace_worker_after_copy):
            with self.assertRaisesRegex(ValueError, "changed.*whippy-worker"):
                with scanner_pair(self.scanner, self.root):
                    self.fail("racing pair released")


if __name__ == "__main__":
    unittest.main()
