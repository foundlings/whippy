"""Keep compiler control output separate from scans of synthetic packages."""
from contextlib import contextmanager
import os
from pathlib import Path
from tempfile import TemporaryDirectory
import time
from unittest.mock import patch

from ui_workspace import check_output


@contextmanager
def metadata_only(root):
    """Permit existing metadata restores and reject newly built artifacts."""
    with TemporaryDirectory(dir=root.parent) as directory:
        output = Path(directory).resolve()
        started = time.time_ns()
        with patch.dict(os.environ, CARGO_TARGET_DIR=str(output)):
            yield
        check_output(root, output, started)
        for marker in output.rglob("invoked.timestamp"):
            if marker.stat().st_mtime_ns >= started:
                raise ValueError(("unexpected build script execution", marker))
