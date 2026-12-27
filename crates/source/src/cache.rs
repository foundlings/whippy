use std::{
    collections::HashMap,
    sync::{Arc, Mutex},
};
use std::sync::atomic::{AtomicUsize, Ordering};
use once_cell::sync::OnceCell;
use crate::{Input, Parsed, SourceError, SyntaxKey};

type Slot<T> = Arc<OnceCell<Arc<T>>>;

/// Only syntax-derived facts belong here.
/// A fixed non-capturing extractor keeps path and policy decisions at the call site.
pub struct FactCache<T> {
    parses: AtomicUsize,
    previous: HashMap<SyntaxKey, Slot<T>>,
    slots: Mutex<HashMap<SyntaxKey, Slot<T>>>,
    extract: fn(&Parsed<'_>) -> T,
}

impl<T: Send + Sync> FactCache<T> {
    #[must_use]
    pub fn new(extract: fn(&Parsed<'_>) -> T) -> Self {
        Self {
            extract,
            parses: AtomicUsize::new(0),
            slots: Mutex::default(),
            previous: HashMap::new(),
        }
    }

    /// Rotate only between complete traversals, never between module batches.
    pub fn advance(&mut self) -> Result<(), SourceError> {
        let slots = self
            .slots
            .get_mut()
            .map_err(|_poison| SourceError::CachePoisoned)?;
        *self.parses.get_mut() = 0;
        self.previous = std::mem::take(slots);
        Ok(())
    }

    #[must_use]
    pub fn parses(&self) -> usize {
        self.parses.load(Ordering::Relaxed)
    }

    pub fn scan(&self, inputs: &[Input<'_>]) -> Vec<Result<Arc<T>, SourceError>> {
        crate::read_batch(inputs, |key, text| {
            // Release the map lock before parsing. Only identical inputs wait on each other.
            let slot = {
                let mut slots = self
                    .slots
                    .lock()
                    .map_err(|_poison| SourceError::CachePoisoned)?;
                Arc::clone(
                    slots
                        .entry(key)
                        .or_insert_with(|| match self.previous.get(&key) {
                            Some(previous) => Arc::clone(previous),
                            None => Arc::default(),
                        }),
                )
            };
            slot.get_or_try_init(|| {
                self.parses.fetch_add(1, Ordering::Relaxed);
                crate::parse(key, text, |parsed| (self.extract)(&parsed)).map(Arc::new)
            })
            .map(Arc::clone)
        })
    }
}

#[cfg(test)]
#[path = "tests/cache.rs"]
mod tests;
