"""Compare no_effect_replace with the pinned driver before and after an edit."""
from ordered_controls import reversal

LINT = "clippy::no_effect_replace"
SOURCE = r"""fn main() {
    let _ = "hello".replace('e', "e");
    let _ = "hello".replacen('l', r"l", 1);
    let _ = "crème".replace('\u{e8}', "è");
    let _ = "line".replace('\n', "\x0a");
    let _ = "hello".replace('e', "E");
    let _ = "hello".replace('e', "ee");
    let _ = Fake.replace('e', "e");
    #[allow(clippy::no_effect_replace)]
    let _ = "hello".replace('e', "e");
}
struct Fake;
impl Fake { fn replace(&self, _: char, _: &str) {} }
"""

if __name__ == "__main__":
    changed = SOURCE.replace("'e',", "'x',").replace("'l',", "'x',").replace(r"'\u{e8}'", "'x'").replace(r"'\n'", "'x'")
    reversal(LINT, SOURCE, (2, 3, 4, 5), changed)
