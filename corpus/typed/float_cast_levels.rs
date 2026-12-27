macro_rules! narrow {
    () => { 3.5_f64 as f32 };
}

fn main() {
    let _ = 3.5_f64 as f32;
    let _ = narrow!();
}

#[warn(clippy::pedantic)]
fn group() {
    let _ = 3.5_f64 as f32;
    let _ = narrow!();
}

#[warn(clippy::cast_possible_truncation)]
fn individual() {
    let _ = 3.5_f64 as f32;
    let _ = narrow!();
}
