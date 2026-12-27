use serde::{Deserialize, Serialize};

#[derive(Clone, Copy, Debug, Serialize, Deserialize, PartialEq, Eq, PartialOrd, Ord)]
#[serde(rename_all = "snake_case")]
pub enum UnsignedWidth {
    U8,
    U16,
    U32,
    U64,
    U128,
}

impl UnsignedWidth {
    #[must_use]
    pub fn named(name: &str) -> Option<Self> {
        match name {
            "u8" => Some(Self::U8),
            "u16" => Some(Self::U16),
            "u32" => Some(Self::U32),
            "u64" => Some(Self::U64),
            "u128" => Some(Self::U128),
            _ => None,
        }
    }

    #[must_use]
    pub fn maximum(self) -> u128 {
        match self {
            Self::U8 => u128::from(u8::MAX),
            Self::U16 => u128::from(u16::MAX),
            Self::U32 => u128::from(u32::MAX),
            Self::U64 => u128::from(u64::MAX),
            Self::U128 => u128::MAX,
        }
    }
}

#[derive(Clone, Copy, Debug, Serialize, Deserialize, PartialEq, Eq)]
#[serde(rename_all = "snake_case")]
pub enum UnsignedOperand {
    Exact(#[serde(with = "super::text")] u128),
    WidenedFrom(UnsignedWidth),
    /// A written call with no trusted bound below its return type.
    OpaqueCall,
    Runtime,
    Unknown,
}

#[derive(Clone, Copy, Debug, Serialize, Deserialize, PartialEq, Eq)]
pub struct UnsignedOperands {
    pub width: UnsignedWidth,
    pub left: UnsignedOperand,
    pub right: UnsignedOperand,
}
