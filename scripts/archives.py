from pathlib import Path
import subprocess
import tempfile


def focus(root, paths):
    """Make only the logged paths differ against a synthetic tree in a fresh archive."""
    if not paths or (root / ".git").exists():
        raise ValueError("expected a fresh archive and nonempty paths")
    for path in paths:
        if (Path(path).is_absolute() or ".." in Path(path).parts or
                not (root / path).resolve().is_relative_to(root.resolve()) or
                not (root / path).is_file()):
            raise ValueError(path)
    subprocess.run(["git", "init", "-q"], cwd=root, check=True)
    subprocess.run(["git", "add", "-f", "."], cwd=root, check=True)
    subprocess.run(["git", "update-index", "--force-remove", "--", *sorted(paths)],
                   cwd=root, check=True)
    tree = subprocess.check_output(["git", "write-tree"], cwd=root, text=True).strip()
    subprocess.run(["git", "add", "-f", "--", *sorted(paths)], cwd=root, check=True)
    return subprocess.check_output(
        ["git", "-c", "user.name=Fixture", "-c", "user.email=fixture@example.invalid",
         "commit-tree", tree, "-m", "Create fixture\n\nCo-Authored-By: GPT-6 <noreply@openai.com>"],
        cwd=root, text=True).strip()
