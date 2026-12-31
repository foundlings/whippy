"""Replay the two-mode control with independent changes to each question list."""
import json
import os
from pathlib import Path
import shutil
import subprocess


def capture_protocol(root, *flags):
    # Record the real protocol without adding instrumentation to the scanner.
    directory = root / "capture"
    directory.mkdir(exist_ok=True)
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
    (directory / "input").unlink(missing_ok=True)
    scan = subprocess.run([scanner, root, "--message-format=json", *flags], capture_output=True,
                          timeout=150,
                          env=dict(os.environ, WHIPPY_CACHE_DIR="", CARGO_NET_OFFLINE="true"))
    return scan, json.loads((directory / "args").read_text()), (directory / "input").read_bytes()


def capture(root):
    scan, args, payload = capture_protocol(root)
    if scan.returncode != 1 or len(json.loads(scan.stdout)["diagnostics"]) != 2:
        raise ValueError((scan.returncode, scan.stderr))
    graph, normal, test = payload.splitlines()
    return args, graph, json.loads(normal), json.loads(test)


def check_reply(label, query, reply, *, extended):
    """Check the exact questions and answers for the two sources in check-mode-cache."""
    method, end = {"normal": ("unwrap", 83), "test": ("expect", 89)}[query["unit"]["mode"]]
    receiver = {"start": 69, "end": 74}
    call = {"start": 69, "end": end}
    owner = {"origin": "builtin", "path": "option::Option"}
    byte = {"integer": "u8"}
    pairs = [
        ({"span": {"start": 64, "end": 66}, "want": "builtin_type_path"}, {"listed": None}),
        ({"span": receiver, "want": "type"}, {"type": {"adt": dict(owner, arguments=[byte])}}),
        ({"span": call, "want": "definition"},
         {"definition": {"method": {"owner": dict(owner, kind="inherent"), "name": method}}}),
        ({"span": call, "want": "literal_extraction"}, {"holds": False}),
    ]
    if extended:
        pairs.append(({"span": call, "want": "type"}, {"type": byte}))
    expected = [{"ask": ask, "answer": answer, "provenance": "source"} for ask, answer in pairs]
    if (query["asks"] != [ask for ask, _ in pairs]
            or reply != {"status": "facts", "facts": expected}):
        raise ValueError((label, method, query, reply))


def check_requests(root):
    args, graph, normal, test = capture(root)
    if [q["unit"]["mode"] for q in (normal, test)] != ["normal", "test"]:
        raise ValueError((normal, test))
    if any(q["targets"]["template_arithmetic"] is not False for q in (normal, test)):
        raise ValueError("expected a control without template arithmetic")
    cache = root / "answers"
    failures = []
    extended = set()

    def batches():
        return {mode: tuple((path.name, path.read_bytes())
                            for path in sorted(cache.glob(f"{mode}.*.answers")))
                for mode in ("normal", "test") if any(cache.glob(f"{mode}.*.answers"))}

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
            check_reply(label, query, reply, extended=query["unit"]["mode"] in extended)
        print(label, "hits with cache and without", observed_hits, flush=True)

    replay("cold", 0, normal, test)
    replay("warm", 2, normal, test)
    for label, query in (("test", test), ("normal", normal)):
        extended.add(label)
        call = next(ask["span"] for ask in query["asks"] if ask["want"] == "definition")
        query["asks"].append({"span": call, "want": "type"})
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
    test["targets"]["template_arithmetic"] = True
    replay("shared template arithmetic", 0, test, normal)
    normal["targets"]["template_arithmetic"] = True
    replay("duplicate template arithmetic", 1, test, normal, changed="normal")
    replay("warm after target changes", 2, test, normal)
    if failures:
        raise ValueError(failures)
