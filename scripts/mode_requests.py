"""Replay the two-mode control with independent changes to each question list."""
import json
import os
from pathlib import Path
import shutil
import subprocess


def capture(root):
    # Record the real protocol without adding instrumentation to the scanner.
    directory = root / "capture"
    directory.mkdir()
    scanner = directory / "whippy"
    shutil.copy2("target/release/whippy", scanner)
    recorder = directory / "whippy-worker"
    recorder.write_text("""#!/usr/bin/env python3
import json
from pathlib import Path
import subprocess
import sys

directory = Path(__file__).parent
payload = sys.stdin.buffer.read()
(directory / "input").write_bytes(payload)
(directory / "args").write_text(json.dumps(sys.argv[1:]))
subprocess.run(["target/release/whippy-worker", *sys.argv[1:]], input=payload, check=True)
""")
    recorder.chmod(0o700)
    scan = subprocess.run([scanner, root, "--message-format=json"], capture_output=True,
                          env=dict(os.environ, WHIPPY_CACHE_DIR="", CARGO_NET_OFFLINE="true"))
    if scan.returncode != 1 or len(json.loads(scan.stdout)["diagnostics"]) != 2:
        raise ValueError((scan.returncode, scan.stderr))
    graph, normal, test = (directory / "input").read_bytes().splitlines()
    return json.loads((directory / "args").read_text()), graph, json.loads(normal), json.loads(test)


def check_requests(root):
    args, graph, normal, test = capture(root)
    if [q["unit"]["mode"] for q in (normal, test)] != ["normal", "test"]:
        raise ValueError((normal, test))
    cache = root / "answers"
    failures = []

    def batches():
        return {path.stem: path.read_bytes() for path in cache.glob("*.answers")}

    def replay(label, hits, *queries, changed=None):
        before = batches()
        payload = graph + b"\n" + b"".join(json.dumps(q).encode() + b"\n" for q in queries)
        replies = []
        observed_hits = []
        for store in (cache, ""):
            run = subprocess.run(
                ["target/release/whippy-worker", *args], input=payload, capture_output=True,
                check=True, env=dict(os.environ, CARGO_NET_OFFLINE="true", WHIPPY_TRACE="1",
                                     WHIPPY_ANSWER_DIR=str(store)))
            trace = run.stderr.decode()
            counts = (trace.count("trace semantic cache fingerprint:"),
                      trace.count("trace semantic cache hit:"))
            observed_hits.append(counts[1])
            if counts != ((1, hits) if store else (0, 0)):
                failures.append((label, counts, hits))
            replies.append([json.loads(line) for line in run.stdout.splitlines()])
        if hits == 2 and batches() != before:
            raise ValueError((label, "full hits must preserve both files"))
        if changed is not None:
            after = batches()
            modes = {"normal", "test"}
            if before.keys() != modes or after.keys() != modes:
                raise ValueError((label, before.keys(), after.keys()))
            rewritten = {mode for mode in modes if before[mode] != after[mode]}
            if rewritten != {changed}:
                failures.append((label, rewritten, changed))
        if replies[0] != replies[1]:
            raise ValueError((label, replies))
        for query, reply in zip(queries, replies[0], strict=True):
            if [fact["ask"] for fact in reply["facts"]] != query["asks"] or not reply["facts"]:
                raise ValueError((label, query, reply))
            method = {"normal": "unwrap", "test": "expect"}[query["unit"]["mode"]]
            if reply["facts"][1]["answer"]["definition"]["method"]["name"] != method:
                raise ValueError((label, method, reply))
            if len(query["asks"]) == 3 and reply["facts"][2]["answer"] != {"type": {"integer": "u8"}}:
                raise ValueError((label, "missing return type", reply))
        print(label, "hits with cache and without", observed_hits, flush=True)

    replay("cold", 0, normal, test)
    replay("warm", 2, normal, test)
    for label, query in (("test", test), ("normal", normal)):
        query["asks"].append(dict(query["asks"][1], want="type"))
        replay(label, 1, normal, test)
    # Transport positions may change. The stored queries and their answers must
    # stay byte-identical, and the next loop checks each reply in its new slot.
    replay("reordered", 2, test, normal)
    test["targets"]["names"].append("extra_target")
    replay("shared reach", 0, test, normal)
    normal["targets"]["names"].append("extra_target")
    replay("duplicate name", 1, test, normal, changed="normal")
    normal["targets"]["listed"].append("core::option::Option::unwrap")
    replay("local listed paths", 1, test, normal, changed="normal")
    test["targets"]["unwraps"] = not test["targets"]["unwraps"]
    replay("local unwrap selection", 1, test, normal, changed="test")
    normal["targets"]["invoked"].append("example_macro")
    replay("shared invocation", 0, test, normal)
    test["targets"]["invoked"].append("example_macro")
    replay("duplicate invocation", 1, test, normal, changed="test")
    if any(q["targets"]["template_casts"] for q in (normal, test)):
        raise ValueError("expected a control without template casts")
    test["targets"]["template_casts"] = True
    replay("shared template casts", 0, test, normal)
    normal["targets"]["template_casts"] = True
    replay("duplicate template casts", 1, test, normal, changed="normal")
    if any(q["targets"]["template_fields"] for q in (normal, test)):
        raise ValueError("expected a control without template fields")
    test["targets"]["template_fields"] = True
    replay("shared template fields", 0, test, normal)
    normal["targets"]["template_fields"] = True
    replay("duplicate template fields", 1, test, normal, changed="normal")
    replay("warm after target changes", 2, test, normal)
    if failures:
        raise ValueError(failures)
