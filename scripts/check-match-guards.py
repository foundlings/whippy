"""Compare simple guards, bound variants and effectful arms."""
from ordered_controls import reversal

LINT = "clippy::needless_match"
SOURCE = """fn f(e: Option<i32>, flag: bool, t: Result<i32, &'static str>) {
    let _ = match e { _ if flag => e, _ => e };
    let _ = match e { Some(x) => Some(x), _ if flag => e, _ => e };
    let _ = match t { Ok(x) => Ok::<_, &'static str>(x), err @ Err(_) => err };
    let _ = match e { _ if side() => e, _ => e };
}
fn side() -> bool { println!("x"); true }
fn main() {}
fn controls(e: Option<i32>, flag: bool, t: Result<i32, &'static str>) {
    let _ = match e { _ if flag => e, _ => Some(2) };
    #[allow(clippy::needless_match)]
    let _ = match e { _ if flag => e, _ => e };
    let _ = match t { Ok(x) => Ok::<_, &'static str>(x), err @ Err(_) => return };
}
"""

if __name__ == "__main__":
    changed = SOURCE.replace('_ if flag => e', '_ if side() => e')
    reversal(LINT, SOURCE, (2, 3, 4), changed, (4,), applicability="MachineApplicable")
