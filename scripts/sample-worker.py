"""Sample a running whippy worker on macOS and print where its busy samples are."""
import re
import subprocess
import time

WAITS = ("cvwait", "semwait", "swtch_pri", "ulock_wait", "semaphore_wait")

for _attempt in range(120):
    found = subprocess.run(["pgrep", "-x", "whippy-worker"], capture_output=True, text=True)
    if found.stdout.split():
        break
    time.sleep(2)
else:
    raise SystemExit("no worker to sample")
time.sleep(60)
subprocess.run(["sample", found.stdout.split()[0], "15", "-file", "scratch/sample.txt"],
               check=True, stdout=subprocess.DEVNULL)
text = open("scratch/sample.txt", errors="replace").read()
top = text.split("Sort by top of stack", 1)[1].split("Binary Images", 1)[0]
groups = {"macro expansion": r"ra_ap_(mbe|tt|syntax_bridge|hir_expand)",
          "parsing and syntax trees": r"ra_ap_(parser|syntax[0-9]|syntax\b)|rowan",
          "types and trait solving": r"ra_ap_(hir_ty|rustc_next_trait_solver|rustc_type_ir)",
          "name resolution and lowering": r"ra_ap_hir_def",
          "interning and salsa": r"ra_ap_intern|salsa",
          "allocation and copying": r"libsystem_(malloc|platform)"}
totals = dict.fromkeys([*groups, "other"], 0)
for line in top.splitlines():
    match = re.match(r"\s+(.*\))\s+(\d+)$", line)
    if not match or any(wait in match[1] for wait in WAITS):
        continue
    name = next((group for group, pattern in groups.items() if re.search(pattern, match[1])),
                "other")
    totals[name] += int(match[2])
busy = sum(totals.values())
for name, count in sorted(totals.items(), key=lambda item: -item[1]):
    print(f"{count * 100 / busy:5.1f}% {name}")
print("busy samples", busy)
