"""Compare shadow binding classifications and reverse each diagnostic class."""
from ordered_controls import reversal

SOURCE = '''#![warn(clippy::shadow_same, clippy::shadow_reuse, clippy::shadow_unrelated)]

macro_rules! generated { ($name:ident) => { let $name = 1; let $name = 2; }; }

fn same(parameter: i32) {
    let direct = 1;
    let direct = direct;
    let borrowed = 1;
    let borrowed = &borrowed;
    let dereferenced = &1;
    let dereferenced = *dereferenced;
    let [array_value] = [3];
    let [array_value] = [array_value];
    let from_parameter = parameter;
    let from_parameter = from_parameter;
    let captured = 7;
    let captured = (|| captured)();
}

fn reuse() {
    let total = 1;
    let total = total + 2;
    let [item] = [3];
    let [item] = [item + 1];
    let captured = 4;
    let captured = (|| captured + 1)();
}

fn unrelated() {
    let item = 1;
    let item = 2;
    let [entry] = [3];
    let [entry] = [4];
}

fn exclusions(flag: bool, value: i32) {
    { let sibling = 1; }
    { let sibling = 2; }
    let _ = if flag { let branch = 1; branch } else { let branch = 2; branch };
    match value { 0 => { let arm = 1; arm }, _ => { let arm = 2; arm } };
    let argument = 0;
    fn nested(argument: i32) -> i32 { argument }
    let Record { field: destructured } = Record { field: 1 };
    generated!(macro_name);
    let _ = nested(1);
}

struct Record { field: i32 }
fn main() {}
'''

if __name__ == "__main__":
    cases = (
        ("clippy::shadow_same", (7, 9, 11, 15), "let direct = direct;", "let distinct_direct = direct;"),
        ("clippy::shadow_reuse", (13, 17, 22, 24, 26), "let total = total + 2;", "let incremented = total + 2;"),
        ("clippy::shadow_unrelated", (31, 33), "let item = 2;", "let replacement = 2;"),
    )
    for lint, lines, before, after in cases:
        changed = SOURCE.replace(before, after, 1)
        reversal(lint, SOURCE, lines, changed, tuple(i for i in lines if before not in SOURCE.splitlines()[i - 1]))
