use crate::Constant;
use serde::{Deserialize, Serialize};

/// The collection type before any overloaded dereference.
#[derive(Debug, Serialize, Deserialize, PartialEq, Eq)]
#[serde(rename_all = "snake_case")]
pub enum IndexedCollection {
    Array { length: Option<usize> },
    SliceOrVec,
    HashMapStringUsizeParameter,
    StringLike,
    LocalWithGet,
}

#[derive(Debug, Serialize, Deserialize, PartialEq, Eq)]
#[serde(rename_all = "snake_case")]
pub enum RangeEnd {
    Unbounded,
    Exclusive(Constant),
    Inclusive(Constant),
}

#[derive(Debug, Serialize, Deserialize, PartialEq, Eq)]
#[serde(rename_all = "snake_case")]
pub enum IndexArgument {
    Element(Constant),
    Range {
        start: Option<Constant>,
        end: RangeEnd,
    },
}

#[derive(Debug, Serialize, Deserialize, PartialEq, Eq)]
pub struct Indexing {
    pub collection: IndexedCollection,
    pub argument: IndexArgument,
}
