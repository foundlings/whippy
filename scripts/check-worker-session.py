"""Check the --serve worker boundary using real workers and broken transports."""
from contextlib import contextmanager
import json
import os
from pathlib import Path
import shutil
import signal
import subprocess
import tempfile

from edit_observations import checked_report, response, same_report
from edit_workspace import CUSTOM, PROVIDER, generate

BINARY = Path("target/release/whippy").resolve()
WORKER = BINARY.with_name("whippy-worker")
TIMEOUT = 180


@contextmanager
def session(binary, root):
    with subprocess.Popen([binary, root, "--serve", "--evidence"], stdin=subprocess.PIPE,
                          stdout=subprocess.PIPE, start_new_session=True,
                          env=dict(os.environ, WHIPPY_CACHE_DIR="")) as child:
        def scan():
            child.stdin.write(b"scan\n")
            child.stdin.flush()
            return response(child.stdout, TIMEOUT)

        try:
            yield scan
            child.stdin.close()
            if child.wait(timeout=TIMEOUT) != 1 or child.stdout.read():
                raise ValueError("incorrect final status or trailing output")
        finally:
            if child.poll() is None:
                os.killpg(child.pid, signal.SIGKILL)
                child.wait()


def live(pid):
    try:
        os.kill(pid, 0)
    except ProcessLookupError:
        return False
    return True


def failure(raw, codes):
    report = json.loads(raw)
    if report["outcome"] != "failed" or len(report["diagnostics"]) != 1:
        raise ValueError(("lost worker failure", report["outcome"]))
    if report["diagnostics"][0]["code"] not in codes:
        raise ValueError(report["diagnostics"])


def install(directory, body):
    temporary = directory / "worker.new"
    temporary.write_text("#!/usr/bin/env python3\nimport os, sys, json\n" + body)
    temporary.chmod(0o755)
    temporary.replace(directory / "whippy-worker")


def broken(directory, fault):
    install(directory, f"""
assert '--session' in sys.argv
header = json.loads(sys.stdin.readline())
members = json.loads(sys.stdin.readline())
graph = json.loads(sys.stdin.readline())
assert members == [] and len(graph["packages"]) == 3
answer = '{{"status":"facts","facts":[]}}'
for _ in range(header['count']):
    assert json.loads(sys.stdin.readline())['asks']
for _ in range(header['count']):
    print(answer)
{fault}
""")


def check(directory):
    binary = directory / "whippy"
    shutil.copy2(BINARY, binary)
    root = directory / "project"
    provider = generate(root, 1, 0)
    log = directory / "starts"

    def install_real(version):
        install(directory, f"""
with open({str(log)!r}, "a") as log:
    print({version!r}, os.getpid(), file=log)
os.execv({str(WORKER)!r}, [{str(WORKER)!r}, *sys.argv[1:]])
""")

    def started(expected):
        starts = [line.split() for line in log.read_text().splitlines()]
        if [row[0] for row in starts] != list(expected):
            raise ValueError(("unexpected starts", starts, expected))
        pid = int(starts[-1][1])
        if not live(pid):
            raise ValueError(("worker not retained", pid))
        return pid

    install_real("a")
    traversal = subprocess.run([binary, root, "--serve", "--traversal-only"], input=b"scan\n",
                               capture_output=True, timeout=TIMEOUT)
    if (traversal.returncode != 3 or log.exists()
            or json.loads(traversal.stdout)["outcome"] != "incomplete"):
        raise ValueError(("traversal started worker or failed", traversal.returncode))

    references = {}
    for source in (CUSTOM, PROVIDER):
        provider.write_text(source)
        run = subprocess.run([BINARY, root, "--message-format=json", "--evidence"],
                             capture_output=True, env=dict(os.environ, WHIPPY_CACHE_DIR=""),
                             timeout=TIMEOUT)
        references[source] = checked_report(run.stdout, status=run.returncode, consumers=1,
                                            custom=source == CUSTOM)

    def compare(scan, source):
        provider.write_text(source)
        report = checked_report(scan(), status=None, consumers=1, custom=source == CUSTOM)
        same_report(references[source], report, "worker session")

    with session(binary, root) as first:
        compare(first, PROVIDER)
        original = started("a")
        compare(first, CUSTOM)
        if started("a") != original:
            raise ValueError("edited scan lost worker")
        with session(binary, root) as second:
            compare(second, PROVIDER)
            other = started("aa")
            if other == original or not live(original):
                raise ValueError("sessions shared a worker")
        if live(other):
            raise ValueError("worker survived EOF")
        install_real("b")
        compare(first, CUSTOM)
        replacement = started("aab")
        if live(original):
            raise ValueError("replacement left old worker alive")
        os.kill(replacement, signal.SIGKILL)
        failure(first(), {"worker_io", "worker_exit", "worker_missing_reply", "worker_json"})
        compare(first, PROVIDER)
        recovered = started("aabb")
        if live(replacement):
            raise ValueError("dead worker not reaped")
    if live(recovered):
        raise ValueError("replacement survived EOF")

    with session(binary, root) as scan:
        for fault, codes in [
            ("print(json.dumps(dict(header, sequence=header['sequence']+1)))", {"worker_frame"}),
            ("print(json.dumps(dict(header, count=header['count']+1)))", {"worker_frame"}),
            ("print(json.dumps(header), end='')", {"worker_missing_reply"}),
            ("print('invalid')", {"worker_json"}),
            ("print(answer); print(json.dumps(header))", {"worker_extra_reply", "worker_json"}),
        ]:
            broken(directory, fault)
            failure(scan(), codes)
        install_real("c")
        compare(scan, PROVIDER)
        last = started("aabbc")
    if live(last) or (root / "target").exists():
        raise ValueError("worker or build artifacts left behind")


if __name__ == "__main__":
    with tempfile.TemporaryDirectory(dir="scratch") as temporary:
        check(Path(temporary).resolve())
    print("worker reuse, isolation, replacement, death, EOF and five broken frames checked")
