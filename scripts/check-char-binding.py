"""Compare manual_pattern_char_comparison with the pinned driver before and after an edit."""
from ordered_controls import reversal

LINT = "clippy::manual_pattern_char_comparison"
SOURCE = """fn main() {}
fn scan(s: &str) {
    let delim = 'a';
    let _ = s.splitn(3, |c: char| c == delim);
    let _ = s.split(|c| delim == c);
    let _ = s.split(|c| c != delim);
    let _ = s.split(|c: char| c.is_numeric());
    struct Custom;
    impl Custom { fn split(self, _: impl Fn(char) -> bool) {} }
    Custom.split(|c| c == delim);
    #[allow(clippy::manual_pattern_char_comparison)]
    let _ = s.split(|c| c == delim);
}
"""

if __name__ == "__main__":
    changed = SOURCE.replace("|c: char| c == delim", "delim").replace("|c| delim == c", "delim")
    reversal(LINT, SOURCE, (4, 5), changed, applicability='MachineApplicable')
