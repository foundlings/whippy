"""Check that a correct final file cannot conceal a changed replacement."""
from pathlib import Path
import runpy
import tempfile
import unittest
from unittest.mock import patch


class OptionEdits(unittest.TestCase):
    def test_rejects_edit_that_rewrites_unchanged_semicolon(self):
        module = runpy.run_path(str(Path(__file__).with_name("check-option-deref.py")))
        verify = module["verify"]
        with tempfile.TemporaryDirectory() as directory, patch.dict(verify.__globals__, CACHE=Path(directory)):
            path = module["FIXTURE"]
            fixture = Path(directory) / path
            fixture.parent.mkdir()
            before = "value.as_ref().map(String::as_str)"
            after = "value.as_deref()"
            message = "called `.as_ref().map(String::as_str)` on an `Option` value"
            fixture.write_text(f"{before};\n" * 18)
            fixture.with_suffix(".fixed").write_text(f"{after};\n" * 18)
            references = []
            rows = []
            for line in range(1, 19):
                references.append(f"error: {message}\n  --> tests/{path}:{line}:1\n"
                                  f"   | ^ help: consider using as_deref: `{after}`\n")
                edit = dict(path=path, line=line, column=1, end_line=line,
                            end_column=len(before) + 1, replacement=after)
                group = dict(applicability="MachineApplicable", edits=[edit])
                rows.append(dict(path=path, code=module["LINT"], line=line, column=1,
                                 message=message, severity="warning", suggestions=[group]))
            fixture.with_suffix(".stderr").write_text("".join(references))
            verify(dict(diagnostics=rows))
            edit = rows[0]["suggestions"][0]["edits"][0]
            edit["end_column"] += 1
            edit["replacement"] += ";"
            with self.assertRaisesRegex(ValueError, "replacement"):
                verify(dict(diagnostics=rows))
