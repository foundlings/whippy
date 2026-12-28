"""Keep side effects, scope and statement boundaries in the comparison."""
from pathlib import Path
from tempfile import TemporaryDirectory

from rule_controls import check, driver, edits, locations, package

NAMES = ("clippy::while_immutable_condition", "clippy::no_effect",
         "clippy::unnecessary_operation", "clippy::redundant_closure_call",
         "clippy::needless_late_init", "clippy::while_let_loop")
SOURCE = r'''#![allow(unused, clippy::all)]
#![warn(clippy::while_immutable_condition, clippy::no_effect,
        clippy::unnecessary_operation, clippy::redundant_closure_call,
        clippy::needless_late_init, clippy::while_let_loop)]
fn read() -> i32 { 7 }
fn submit(_: i32) {}
struct Score(i32);
struct Handle(i32);
impl Drop for Handle { fn drop(&mut self) { submit(self.0); } }
fn exercise(out: &mut Vec<i32>, ready: bool, mut counter: i32) {
    submit(read());
    out.push(read());
    Handle(read());
    if ready { submit(read()); }
    counter += read();
    Score(read());
    let keep = || read();
    let _snapshot = keep();
    let next = || read();
    counter = next();
    let next = || read();
    counter = next();
    counter = next();
    let value: i32;
    // This comment belongs to the assignment.
    if ready { value = read(); } else { value = counter; }
    loop {
        if let Some(x) = out.pop() { submit(x); } else { submit(value); break; }
    }
    loop {
        let Some(y) = out.pop() else { break };
        submit(y);
    }
}
fn loops(mut ready: bool) {
    let n = 7;
    while n == 1 { if n == 1 { break; } }
    while ready { ready=false; }
    let mut counter = 1;
    while counter < 4 { counter*=2; }
    let mut assigned: i32;
    assigned = 1;
    let selected;
    if let Some(x) = Some(4) { selected = x; } else { selected = 0; }
    #[allow(clippy::no_effect)]
    2;
    [3; 6];
}
fn main() {}
'''
EDIT = (SOURCE.replace("Score(read());", "submit(read());")
        .replace("counter = next();", "submit(next());", 1)
        .replace("while n == 1", "if n == 1").replace("if n == 1 { break; }", "if n == 1 { return; }")
        .replace("[3; 6];", "submit(3);")
        .replace("let value: i32;", "let mut value: i32 = 0;")
        .replace("let Some(y) = out.pop() else { break };",
                 "let Some(y) = out.pop() else { submit(1); break };"))


def main():
    with TemporaryDirectory(dir="scratch") as tmp:
        folder = Path(tmp).resolve()
        root = package(folder)
        reports = []
        for source, expected in ((SOURCE, sorted(NAMES)), (EDIT, [])):
            oracle = driver(folder, source, NAMES)
            found = sorted(site.lint for site in locations(oracle).elements())
            if found != expected:
                raise AssertionError((found, expected))
            reports.append((source, check(root, source, NAMES, oracle)))
        edits(root, *reports)
        print("outer operations, scoped closures and conditional exits matched through reversal")


if __name__ == "__main__":
    main()

