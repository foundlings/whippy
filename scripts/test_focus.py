import subprocess
import tempfile
import unittest
from pathlib import Path
from archives import focus


class Selection(unittest.TestCase):
    def test_only_logged_files_participate_even_under_ignore_rules(self):
        with tempfile.TemporaryDirectory(dir="scratch") as temp:
            root = Path(temp)
            (root / ".gitignore").write_text("ignored.rs\n!other.rs\n")
            for path in ["ignored.rs", "selected.rs", "other.rs"]:
                (root / path).write_text("fn f(){}")
            selected = {"selected.rs", "ignored.rs"}
            commit = focus(root, selected)
            def git(*args):
                return set(subprocess.check_output(["git", *args], cwd=root, text=True).splitlines())
            self.assertEqual(git("diff", "--name-only", commit, "--"), selected)
            self.assertEqual(git("ls-files", "--others", "--exclude-standard"), set())
            self.assertEqual((root / "ignored.rs").read_text(), "fn f(){}")


if __name__ == "__main__":
    unittest.main()
