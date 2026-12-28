"""Target modes shared by both disposable Clippy UI workspaces."""
import re


def compiler_flags(source):
    return re.findall(r"(?m)^[ \t]*//@[ \t]*compile-flags:[ \t]*([^\n]+)", source)


def test_target(source, flags):
    """Approximate a test harness for standalone written test attributes."""
    return (any("--test" in flag.split() for flag in flags)
            or any(line.strip() == "#[test]" for line in source.splitlines()))
