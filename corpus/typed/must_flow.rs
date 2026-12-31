#![warn(clippy::double_must_use)]
use std::ops::ControlFlow;

#[must_use]
struct Signal;

#[must_use]
fn active_first() -> Result<(), ()> {
    Ok(())
}

#[cfg_attr(all(), must_use, deprecated)]
fn active_cfg_first() -> Result<(), ()> {
    Ok(())
}

#[cfg_attr(all(), deprecated, must_use)]
fn active_cfg_last() -> Result<(), ()> {
    Ok(())
}

#[must_use]
fn imported_control_flow() -> ControlFlow<std::convert::Infallible, Signal> {
    ControlFlow::Continue(Signal)
}

#[must_use = "caller supplied a reason"]
fn reasoned() -> Result<(), ()> {
    Ok(())
}

#[cfg_attr(any(), must_use)]
fn inactive() -> Result<(), ()> {
    Ok(())
}

#[must_use]
fn default_continue() -> ControlFlow<std::convert::Infallible> {
    ControlFlow::Continue(())
}

#[must_use]
fn ordinary_continue() -> ControlFlow<std::convert::Infallible, u8> {
    ControlFlow::Continue(1)
}

#[allow(clippy::double_must_use)]
#[must_use]
fn locally_suppressed() -> Result<(), ()> {
    Ok(())
}

#[expect(clippy::double_must_use)]
#[must_use]
fn locally_expected() -> Result<(), ()> {
    Ok(())
}

mod shadowed {
    struct Infallible;
    enum ControlFlow<B, C = ()> {
        Continue(C),
        Break(B),
    }

    #[must_use]
    fn local_names_are_not_standard() -> ControlFlow<Infallible, super::Signal> {
        ControlFlow::Continue(super::Signal)
    }
}

fn main() {}
