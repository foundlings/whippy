"""Own one replay tree without touching inputs or concurrent runs."""
from contextlib import contextmanager
from pathlib import Path
import tempfile


@contextmanager
def replay_directory(prefix, *, keep):
    if keep:
        path = Path(tempfile.mkdtemp(prefix=prefix, dir="scratch"))
        print(path.resolve(), flush=True)
        yield path
    else:
        with tempfile.TemporaryDirectory(prefix=prefix, dir="scratch") as directory:
            yield Path(directory)
