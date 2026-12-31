#![warn(clippy::needless_as_bytes)]
#![allow(dead_code)]

fn measure(label: &str, owned: String) {
    let _ = label.as_bytes().len(); // hit:label
    let _ = label.bytes().len(); // hit:label
    let _ = owned.as_bytes().is_empty(); // hit:owned
    println!("length {}", label.as_bytes().len()); // hit:label
    println!("length {}", "north".bytes().len()); // hit:"north"
    println!("length {}", owned.as_bytes().len()); // hit:owned
    println!("length {}", owned.bytes().len()); // hit:owned
    let _ = label.as_bytes().last();
    println!("{:?}", label.bytes().next());
    println!("owned.as_bytes().len()");
}

mod custom {
    pub struct Packet;
    impl Packet {
        pub fn bytes(&self) -> &[u8] { &[3] }
        pub fn as_bytes(&self) -> &[u8] { &[4] }
    }
    fn observe(packet: Packet) {
        println!("{}", packet.bytes().len());
        let _ = packet.as_bytes().is_empty();
    }
}

mod extension {
    trait Buffer { fn bytes(&self) -> &[u8]; }
    impl Buffer for String {
        fn bytes(&self) -> &[u8] { &[9] }
    }
    fn observe(payload: String) {
        let erased: &dyn Buffer = &payload;
        let _ = erased.bytes().len();
        let _ = payload.bytes().is_empty(); // hit:payload
    }
}

fn shadowed(label: &str) {
    macro_rules! println { ($fmt:literal, $arg:expr) => { stringify!($arg) }; }
    let _ = println!("{}", label.as_bytes().len());
}

#[allow(clippy::needless_as_bytes)]
fn allowed(label: &str) { let _ = label.as_bytes().len(); }

#[expect(clippy::needless_as_bytes)]
fn expected(label: &str) { let _ = label.as_bytes().len(); }

fn main() {}
