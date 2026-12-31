#![allow(dead_code)]
#![warn(clippy::map_identity)]

fn identity_result() {
    let _: Result<u32, u32> = Ok(1).map_err(|error| error); // hit
}

fn standard_identity(value: Result<u32, u32>) {
    let _ = value.map_err(std::convert::identity); // hit
}

fn explicit_parameter() {
    let _: Result<u32, u32> = Ok(1).map_err(|error: u32| error); // quiet
}

fn explicit_identity() {
    let _: Result<u32, u32> = Ok(1).map_err(std::convert::identity::<u32>); // quiet
}

fn changed_error() {
    let _: Result<u32, u32> = Ok::<u32, u32>(1).map_err(|error| error + 1); // quiet
}

struct User;

impl User {
    fn map_err(self, callback: impl FnOnce(u8) -> u8) -> Self {
        let _ = callback(1);
        self
    }
}

fn custom_method() {
    let _ = User.map_err(|error| error); // quiet
}

#[allow(clippy::map_identity)]
fn allowed() {
    let _: Result<u32, u32> = Ok(1).map_err(|error| error); // quiet
}

#[expect(clippy::map_identity)]
fn expected() {
    let _: Result<u32, u32> = Ok(1).map_err(|error| error); // quiet
}

fn main() {}
