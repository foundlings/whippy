//! Semantic requests borrow syntax handles only during planning.
use super::{
    Status,
    syntax::{NodeHandle, SyntaxAccess},
};

#[stabby::stabby]
#[derive(Clone, Copy, Debug, Eq, PartialEq)]
#[repr(u8)]
pub enum Query {
    Type,
    Definition,
}

#[stabby::stabby]
#[derive(Clone, Copy)]
pub struct PlanAccess {
    pub syntax: SyntaxAccess,
    pub ask: extern "C" fn(NodeHandle, Query) -> Status,
}
