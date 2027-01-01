"""Target modes shared by both disposable Clippy UI workspaces."""
import re


def compiler_flags(source):
    return re.findall(r"(?m)^[ \t]*//@[ \t]*compile-flags:[ \t]*([^\n]+)", source)


def test_target(source, flags):
    """Approximate explicit test cfg and written test attributes with a test target."""
    return (any("--test" in flag.split() or flag.split() in (["--cfg", "test"], ["--cfg=test"])
                for flag in flags)
            or any(line.strip() == "#[test]" for line in source.splitlines()))
