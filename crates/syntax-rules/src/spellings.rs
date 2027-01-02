//! Share one lazy file census across rules that can prove absence by spelling.
use std::{cell::OnceCell, collections::HashMap};
use ra_ap_syntax::TextRange;

pub struct Spellings<'a> {
    text: &'a str,
    words: OnceCell<HashMap<&'a str, usize>>,
}

impl<'a> Spellings<'a> {
    #[must_use]
    pub fn new(text: &'a str) -> Self {
        Self {
            text,
            words: OnceCell::new(),
        }
    }

    pub(crate) fn unique(&self, spelling: &str) -> bool {
        let words = self.words.get_or_init(|| {
            // Include macro inputs, comments, and implicit format captures.
            let mut counts = HashMap::new();
            for word in self
                .text
                .split(|c: char| !c.is_alphanumeric() && c != '_')
                .filter(|w| !w.is_empty())
            {
                *counts.entry(word).or_insert(0) += 1;
            }
            counts
        });
        words.get(spelling) == Some(&1)
    }

    pub(crate) fn unique_after(&self, spelling: &str, ignored: usize) -> bool {
        self.words
            .get_or_init(|| {
                let mut counts = HashMap::new();
                for word in self
                    .text
                    .split(|c: char| !c.is_alphanumeric() && c != '_')
                    .filter(|w| !w.is_empty())
                {
                    *counts.entry(word).or_insert(0) += 1;
                }
                counts
            })
            .get(spelling)
            .is_some_and(|count| count.saturating_sub(ignored) == 1)
    }

    pub(crate) fn identifier(&self, range: TextRange) -> Option<&str> {
        let name = self
            .text
            .get(usize::from(range.start())..usize::from(range.end()))?;
        Some(name.strip_prefix("r#").unwrap_or(name))
    }

    pub(crate) fn ascii(&self) -> bool {
        self.text.is_ascii()
    }
}
