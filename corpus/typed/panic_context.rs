#![warn(clippy::panic)]
fn ordinary() {
    panic!("ordinary");
}
#[deny(clippy::panic)]
mod helpers {
    pub fn ordinary() { panic!("ordinary helper"); }
}
#[test]
fn case() { panic!("test"); }
#[cfg(test)]
mod tests {
    pub fn helper() { panic!("test helper"); }
    #[test]
    fn case() { panic!("nested test"); }
}
#[allow(clippy::panic)]
fn allowed() { panic!("allowed"); }
