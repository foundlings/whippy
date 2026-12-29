use super::lower;
use crate::future_site::check_site;
use whippy_evidence::FutureCheck;

#[test]
fn requires_the_written_shape_and_semantic_evidence() {
    check_site(
        "fn f() { let one = async /* capture */ move { x.await }; let many = async move { x(); y.await }; }",
        lower,
        FutureCheck::Expression,
        "async /* capture */ move { x.await }",
    );
}
