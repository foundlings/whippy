"""Compare needless_character_iteration with the pinned driver before and after an edit."""
from ordered_controls import reversal

LINT = "clippy::needless_character_iteration"
SOURCE = r"""fn main() {}
fn scan(s: &str) {
    let _ = s.chars().all(|c| { let alias = c; alias.is_ascii() });
    let _ = s.chars().any(|x| { let a = x; !a.is_ascii() });
    let _ = s.chars().all(|c| { let a = 'a'; a.is_ascii() });
    let _ = s.chars().any(|x| { let a = x; a.is_ascii() });
    let _ = s.chars().all(|c| { println!("{c}"); let a = c; a.is_ascii() });
    #[allow(clippy::needless_character_iteration)]
    let _ = s.chars().all(|c| { let a = c; a.is_ascii() });
}
"""

if __name__ == "__main__":
    changed = SOURCE.replace("alias.is_ascii()", "!alias.is_ascii()").replace("!a.is_ascii()", "a.is_ascii()")
    reversal(LINT, SOURCE, (3, 4), changed, applicability="MachineApplicable")
