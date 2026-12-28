fn _quiet() {}
fn hidden() {}
unsafe fn unused_unsafe() {}
fn called() {}
fn indirect() {}
fn r#async() {}
pub fn exposed() { fn local() {} }
fn isolated() { fn inner() {} }
#[allow(dead_code)]
fn ignored() {}
#[expect(dead_code)]
fn expected() {}
#[deny(dead_code)]
fn denied() {}
#[cfg(any())]
fn inactive() {}
#[allow(unused)]
fn group() {}
fn main() {
    called();
    let _value = indirect;
    println!("here");
}
