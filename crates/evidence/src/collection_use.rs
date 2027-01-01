use serde::{Deserialize, Serialize};

/// Standard collection types and method identities needed by written checks.
#[derive(Clone, Copy, Debug, Serialize, Deserialize, PartialEq, Eq, PartialOrd, Ord, Hash)]
#[serde(rename_all = "snake_case")]
pub enum CollectionUse {
    Length,
    HasIsEmpty,
    HasIsEmptyBefore147,
    MacroZero,
    MacroOne,
    EmptyArrayComparison,
    EmptyStringComparison,
    SliceOrDequeGet,
    SliceFirst,
    PrimitiveSliceSort,
    MapOrSetGet,
    HashSetContains,
    BTreeSetContains,
    HashSetInsert,
    BTreeSetInsert,
}
