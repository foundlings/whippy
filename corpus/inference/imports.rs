use std::path::{Path, PathBuf};
use std::net::SocketAddr;
use std::fmt::Write;
use std::collections::HashMap as Map;
pub use std::io::Read;
#[allow(unused_imports)]
use std::fs::File;
use std::sync::{Mutex, RwLock};
use std::io::Result as _;

fn main() {
    let _ = PathBuf::new();
    let _map = Map::<String, String>::new();
    let mut text = String::new();
    let _ = text.write_str("bound");
}
