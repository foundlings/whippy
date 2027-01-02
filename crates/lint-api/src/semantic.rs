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

/// Add planning to a library that already exports syntax and contract callbacks.
#[macro_export]
macro_rules! export_semantic_plan {
    ($plan:path) => {
        #[stabby::export]
        pub extern "C" fn whippy_plan_v1(
            rule: u32,
            access: $crate::semantic::PlanAccess,
        ) -> $crate::Status {
            match ::std::panic::catch_unwind(|| $plan(rule, access)) {
                Ok(Ok(())) => $crate::Status::Ok,
                Ok(Err(status)) => status,
                Err(_) => $crate::Status::Panicked,
            }
        }
    };
}
