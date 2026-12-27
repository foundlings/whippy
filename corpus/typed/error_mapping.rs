#![warn(clippy::map_err_ignore)]
struct Other;
impl Other {
    fn map_err(self, f: impl FnOnce(u8) -> u8) -> u8 { f(0) }
}
fn direct(x: Result<(), u8>) {
    let _ = x.map_err(|_| 42);
    let _ = x.map_err(|_err| 42);
    let _ = Other.map_err(|_| 42);
}
#[deny(clippy::map_err_ignore)]
fn printed(x: Result<(), u8>) {
    println!("{:?}", x.map_err(|_| 42));
    println!("{:?}", x.map_err(|_err| 42));
    println!("{:?}", Other.map_err(|_| 42));
}
#[allow(clippy::map_err_ignore)]
fn quiet(x: Result<(), u8>) {
    let _ = x.map_err(|_| 42);
}
fn main() {}
