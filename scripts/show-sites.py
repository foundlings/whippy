"""Print the source line of every `path:line:column` entry, for triage."""
from pathlib import Path
import sys

root = Path(sys.argv[1])
for entry in Path(sys.argv[2]).read_text().splitlines():
    location = entry.split()[0]
    path, line, column = location.rsplit(":", 2)
    lines = (root / path).read_text().splitlines()
    text = lines[int(line) - 1]
    print(f"{location} @{column}: {text.strip()[:150]}  | {text[int(column) - 1:][:60]}")
