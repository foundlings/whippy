use super::lower;
use crate::future_site::check_site;
use whippy_evidence::FutureCheck;

#[test]
fn requires_the_written_shape_and_semantic_evidence() {
    check_site(
        "fn f() { let nested = async { make() }; let once = async { make().await }; }",
        lower,
        FutureCheck::Expression,
        "make()",
    );
}
