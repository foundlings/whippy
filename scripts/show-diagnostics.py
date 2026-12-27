"""Print lint, primary line:column and the outermost call-site line of JSON diagnostics."""
import json
import sys

for line in open(sys.argv[1]):
    if not line.startswith("{"):
        continue
    record = json.loads(line)
    if not record.get("code"):
        continue
    span = next(item for item in record["spans"] if item["is_primary"])
    outer = span
    while outer.get("expansion"):
        outer = outer["expansion"]["span"]
    print(record["code"]["code"], f"{span['file_name']}:{span['line_start']}:{span['column_start']}",
          f"outer={outer['line_start']}:{outer['column_start']}")
