#![warn(clippy::manual_div_ceil)]

macro_rules! bucket_width {
    () => { 9 };
}

fn main() {
    let amount = 37u32;
    let rounded = (amount + 8) / bucket_width!();
    let wrong_adjustment = (amount + 7) / bucket_width!();
    let wrong_width = (amount + 9) / bucket_width!();
    let _ = (rounded, wrong_adjustment, wrong_width);
}
