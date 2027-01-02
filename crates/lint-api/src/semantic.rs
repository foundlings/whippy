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

/// Completion of a planning callback. Cancellation discards all queued requests.
#[stabby::stabby]
#[derive(Clone, Copy)]
#[repr(C, u8)]
pub enum PlanResult {
    Submit,
    Cancelled,
    Failed(Status),
}

/// Add planning to a library that already exports syntax and contract callbacks.
#[macro_export]
macro_rules! export_semantic_plan {
    ($plan:path) => {
        #[stabby::export]
        pub extern "C" fn whippy_plan_v1(
            rule: u32,
            access: $crate::semantic::PlanAccess,
        ) -> $crate::semantic::PlanResult {
            match ::std::panic::catch_unwind(|| $plan(rule, access)) {
                Ok(Ok(result)) => result,
                Ok(Err(status)) => $crate::semantic::PlanResult::Failed(status),
                Err(_) => $crate::semantic::PlanResult::Failed($crate::Status::Panicked),
            }
        }
    };
}
