"""Identify real candidate merges by first parent, time and primary source snippets."""
from pathlib import Path
import os
from dataclasses import dataclass
import re
from oracle import Site, classify


@dataclass(frozen=True)
class Commit:
    sha: str
    base: str
    head: str
    timestamp: int


@dataclass
class Capture:
    base: str
    findings: list[Site]
    lines: dict[tuple[str, int], str]
    compiler: int


def parse_capture(text):
    base = re.search(r"^candidate base sha: ([a-f0-9]{40})$", text, re.MULTILINE)
    if not base:
        raise ValueError("missing base SHA")
    result = Capture(base[1], [], {}, 0)
    for item in re.split(r"(?=^error)", text, flags=re.MULTILINE):
        if not item.startswith("error") or item.startswith("error: could not compile"):
            continue
        header, _, body = item.partition("\n")
        if re.match(r"error\[E\d+\]: |error: (?:no rules expected |cannot find attribute |implementation of .* is not general enough|expected `|daemon compilation did not complete)", header):
            result.compiler += 1
            continue
        block = body.partition("\n\n")[0]
        span = re.match(r"\s*--> (.+):(\d+):(\d+)$", block, re.MULTILINE)
        if not span or not header.startswith("error: "):
            raise ValueError(header)
        message = header.removeprefix("error: ")
        try:
            name = classify(message, block)
        except ValueError:
            for prefix, fallback in [("unused import", "unused_imports"),
                                     ("unused variable:", "unused_variables"),
                                     ("unreachable pattern", "unreachable_patterns"),
                                     ("use of deprecated ", "deprecated")]:
                if message.startswith(prefix):
                    name = fallback
                    break
            else:
                raise
        path = Path(os.path.normpath(span[1]))
        if path.is_absolute() or ".." in path.parts:
            raise ValueError(path)
        site = Site(name, str(path), int(span[2]), int(span[3]))
        result.findings.append(site)
        line = re.search(rf"^\s*{site.line} \| (.+)$", block, re.MULTILINE)
        if line:
            result.lines[site.path, site.line] = line[1].strip().removeprefix("/ ").strip()
    return result


def identify(evidence, commits, timestamp, source):
    if not evidence.lines or any((s.path, s.line) not in evidence.lines for s in evidence.findings):
        return []
    matches = []
    for commit in commits:
        if commit.base != evidence.base or commit.timestamp > timestamp:
            continue
        for (path, line), shown in evidence.lines.items():
            actual = source(commit.sha, path)
            if not actual or line > len(actual) or actual[line-1].strip() != shown:
                break
        else:
            matches.append(commit)
    return matches
