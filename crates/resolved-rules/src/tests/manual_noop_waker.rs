use super::lower;
use crate::future_site::check_site;
use whippy_evidence::FutureCheck;

#[test]
fn requires_the_written_shape_and_semantic_evidence() {
    check_site(
        "impl Wake for A { fn wake(self) {} } impl Wake for B { fn wake(self) { act(); } } #[clippy::msrv = \"1.84\"] impl Wake for C { fn wake(self) {} }",
        lower,
        FutureCheck::WakeImplementation,
        "Wake",
    );
}
