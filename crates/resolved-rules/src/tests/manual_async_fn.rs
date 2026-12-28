use super::lower;
use crate::future_site::check_site;
use whippy_evidence::FutureCheck;

#[test]
fn requires_the_written_shape_and_semantic_evidence() {
    check_site(
        "#[inline] fn f() -> impl Future<Output = ()> { async {} } fn g() -> impl Future<Output = ()> { let x = 0; async {} }",
        lower,
        FutureCheck::FunctionReturn,
        "fn f() -> impl Future<Output = ()> { async {} }",
    );
}
