#![warn(clippy::redundant_field_names)]
#![allow(unused)]
struct Row { key: u32 }
struct Keyword { r#type: u8 }
const VALUE: u32 = 7;
fn main() {
    let key = 1;
    let r#type = 2;
    macro_rules! create {
        (plain) => { Row { key: key } };
        (raw) => { Keyword { r#type: r#type } };
        (unused) => { Row { key: key } };
        ($name:ident) => {{
            let _ = Row { key: $name };
            let _ = Row { $name: key };
            let _ = Row { $name: $name };
            let _ = Row { key: crate::VALUE };
            let _ = Row { key: (key) };
            Row { key }
        }};
    }
    macro_rules! never { () => { Row { key: key } } }
    macro_rules! quiet { ($e:expr) => { $e + 1 } }
    let _ = create!(plain);
    let _ = create!(plain);
    #[deny(clippy::redundant_field_names)]
    let _ = create!(raw);
    #[allow(clippy::redundant_field_names)]
    let _ = create!(plain);
    let _ = create!(key);
    let _ = quiet!(key);
}
