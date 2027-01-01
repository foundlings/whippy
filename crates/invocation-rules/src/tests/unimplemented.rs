use super::{NAMES, check};
use crate::example;
use whippy_evidence::Origin;

#[test]
fn reports_only_the_standard_macro() {
    let invocation = example(false);
    assert_eq!(NAMES, ["unimplemented"]);
    assert!(check(&invocation, Origin::Builtin, "std::unimplemented").is_some());
    assert!(check(&invocation, Origin::Builtin, "core::unimplemented").is_some());
    assert!(check(&invocation, Origin::Local, "std::unimplemented").is_none());
    assert!(check(&invocation, Origin::Builtin, "crate::unimplemented").is_none());
    assert!(check(&invocation, Origin::Builtin, "std::todo").is_none());
}
