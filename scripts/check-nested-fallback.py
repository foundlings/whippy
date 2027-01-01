"""Compare or_fun_call diagnostics and edits across a change and reversal."""
from ordered_controls import reversal

LINT = "clippy::or_fun_call"
SOURCE = """#![warn(clippy::or_fun_call)]
fn main() {}
fn slow() -> i32 { 3 }
fn run(opt: Option<i32>) {
    let _ = opt.unwrap_or({ slow() });
    let _ = opt.unwrap_or(slow() + 2);
    let _ = opt.unwrap_or({ let n = slow(); n + 2 });
    let _ = opt.map_or(slow() + 2, |n| n);
    let _ = opt.unwrap_or(1 + 2);
    let _ = opt.unwrap_or_else(|| slow() + 2);
    #[allow(clippy::or_fun_call)]
    let _ = opt.unwrap_or(slow() + 2);
}
struct Other;
impl Other { fn unwrap_or(self, n: i32) -> i32 { n } }
fn custom() { let _ = Other.unwrap_or(slow() + 2); }
"""

if __name__ == "__main__":
    changed = SOURCE.replace("{ slow() }", "{ 3 }").replace("slow() +", "3 +").replace("= slow();", "= 3;")
    reversal(LINT, SOURCE, (5, 6, 7, 8), changed, applicability="HasPlaceholders")
