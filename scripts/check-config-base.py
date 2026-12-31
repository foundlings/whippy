"""Check changed-only restrictions against literal tracked configuration paths."""
from collections import Counter
import json
import os
from pathlib import Path
import subprocess
from tempfile import TemporaryDirectory

from rule_controls import BINARY, package

OLD = 'disallowed-methods = ["std::thread::sleep"]\n'
BOTH = 'disallowed-methods = ["std::thread::sleep", "std::env::var"]\n'
SOURCE = """fn main() {
    let _ = std::env::var("COLOR");
    std::thread::sleep(std::time::Duration::ZERO);
}
"""
NEW_SITE = ("clippy::disallowed_methods", "main.rs", 2, 13, "warning")
OLD_SITE = ("clippy::disallowed_methods", "main.rs", 3, 5, "warning")


def exercise(root, config, failures):
    config.parent.mkdir(exist_ok=True)
    env = dict(os.environ, CLIPPY_CONF_DIR=str(config.parent), WHIPPY_CACHE_DIR="",
               CARGO_NET_OFFLINE="true", GIT_AUTHOR_NAME="control", GIT_COMMITTER_NAME="control",
               GIT_AUTHOR_EMAIL="control@example.invalid", GIT_COMMITTER_EMAIL="control@example.invalid")

    def git(*args):
        return subprocess.check_output(["git", *args], cwd=root, env=env, text=True).strip()

    def snapshot():
        git("add", ".")
        return git("commit-tree", git("write-tree"), "-m", "reference")

    (root / "main.rs").write_text(SOURCE)
    git("init", "-q")
    absent = snapshot()
    config.write_text(OLD)
    tracked = snapshot()
    for label, base, text, wanted in [
        ("addition", tracked, BOTH, [NEW_SITE]),
        ("removal", tracked, "disallowed-methods = []\n", []),
        ("unchanged", tracked, OLD, []),
        ("new config", absent, BOTH, [NEW_SITE, OLD_SITE]),
    ]:
        config.write_text(text)
        result = subprocess.run([BINARY, root, "--changed", base, "--message-format=json"],
                                env=env, capture_output=True, text=True, timeout=120)
        report = json.loads(result.stdout)
        actual = Counter((row["code"], row["path"], row["line"], row["column"], row["severity"])
                         for row in report["diagnostics"])
        outcome = (1, "findings") if wanted else (3, "incomplete")
        if (actual != Counter(wanted) or (result.returncode, report["outcome"]) != outcome
                or report["comparison"]["changed_paths"] != int(label != "unchanged")):
            failures.append((str(config.relative_to(root)), label, wanted, actual, result.returncode))


def main():
    failures = []
    for path in ("clippy.toml", "rules[1]/clippy.toml"):
        with TemporaryDirectory(dir="scratch") as folder:
            root = package(Path(folder).resolve())
            exercise(root, root / path, failures)
    if failures:
        raise ValueError(failures)
    print("Eight restriction comparisons matched for ordinary and bracketed config paths")


if __name__ == "__main__":
    main()
