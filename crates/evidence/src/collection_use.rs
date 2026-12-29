use serde::{Deserialize, Serialize};

/// Standard collection types and method identities needed by written checks.
#[derive(Clone, Copy, Debug, Serialize, Deserialize, PartialEq, Eq, PartialOrd, Ord, Hash)]
#[serde(rename_all = "snake_case")]
pub enum CollectionUse {
    Length,
    EmptyArrayComparison,
    EmptyStringComparison,
    SliceOrDequeGet,
    SliceFirst,
    PrimitiveSliceSort,
    MapOrSetGet,
}
