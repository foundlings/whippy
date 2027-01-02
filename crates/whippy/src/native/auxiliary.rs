//! Revalidate declared inputs once per selection and scan. Only retain
//! immutable, serialized tables across requests, keyed by their contents.
use std::{collections::HashMap, rc::Rc};

pub(super) type Key = blake3::Hash;

#[derive(Default)]
pub(super) struct Tables {
    pub(super) active: HashMap<usize, Key>,
    pub(super) values: HashMap<Key, Rc<str>>,
    pub(super) built: usize,
    #[cfg(unix)]
    bytes: usize,
}

#[cfg(unix)]
mod unix {
    use super::{Key, Tables};
    use crate::{native::Native, policy::Gap};
    use std::{
        collections::{BTreeSet, HashMap},
        path::Path,
    };
    use whippy_lint_host::{Auxiliary, auxiliary};

    #[derive(Debug, thiserror::Error)]
    enum Error {
        #[error(transparent)]
        Input(#[from] auxiliary::Error),
        #[error(transparent)]
        Encode(#[from] serde_json::Error),
        #[error("native auxiliary table limit exceeded")]
        Limit,
    }

    impl Tables {
        fn prepare(&mut self, root: &Path, selection: &Auxiliary) -> Result<Key, Error> {
            let table = auxiliary::read(root, &selection.files, &selection.directories)?;
            let mut digest = blake3::Hasher::new();
            serde_json::to_writer(&mut digest, &table)?;
            let key = digest.finalize();
            if self.values.contains_key(&key) {
                return Ok(key);
            }
            const LIMIT: usize = 16 * 1024 * 1024;
            let value = serde_json::to_string(&table)?;
            if self.values.len() >= 128 || self.bytes.saturating_add(value.len()) > LIMIT {
                self.values
                    .retain(|id, _| self.active.values().any(|current| current == id));
                self.bytes = self.values.values().map(|v| v.len()).sum();
                if self.values.len() >= 128 || self.bytes.saturating_add(value.len()) > LIMIT {
                    return Err(Error::Limit);
                }
            }
            self.built += 1;
            self.bytes += value.len();
            self.values.insert(key, value.into());
            Ok(key)
        }
    }

    impl Native {
        pub(crate) fn prepare(&mut self, root: &Path, gaps: &mut BTreeSet<Gap>) {
            self.tables.active.clear();
            let mut selections = HashMap::new();
            for (index, (rule, _)) in self.rules.iter().enumerate() {
                let Some(selection) = &rule.auxiliary else {
                    continue;
                };
                let result = selections
                    .entry(selection)
                    .or_insert_with(|| self.tables.prepare(root, selection));
                match result {
                    Ok(key) => {
                        self.tables.active.insert(index, *key);
                    },
                    Err(error) => {
                        gaps.insert(Gap::NativeLint {
                            path: root.to_owned(),
                            message: format!("{}: {error}", rule.id),
                        });
                    },
                }
            }
        }
    }
}
