#![crate_type = "lib"]
#![warn(clippy::unnecessary_lazy_evaluations)]

const COUNT: u32 = 42;

pub fn simple(flag: bool) {
    let _ = flag.then(|| 7); // positive
    let _ = flag.then(|| COUNT); // positive
    let _ = flag.then(|| {}); // positive
    let _ = flag.then(|| -> &[u8] { &[] }); // positive
}

pub fn effects(flag: bool, action: impl Fn() -> u32) {
    let _ = flag.then(&action);
    let _ = flag.then(|| {
        let value = action();
        value + 1
    });
}

pub struct Custom;

impl Custom {
    pub fn then<T>(self, action: impl FnOnce() -> T) -> T {
        action()
    }
}

pub fn custom() {
    let _ = Custom.then(|| 7);
}

#[clippy::msrv = "1.61"]
pub fn old_target(flag: bool) {
    let _ = flag.then(|| 7);
}
