#![warn(clippy::manual_div_ceil)]

macro_rules! bucket_width {
    () => { 9 };
}

macro_rules! custom_width {
    () => { custom_dimension() };
}

fn custom_dimension() -> u32 {
    9
}

fn main() {
    let amount = 37u32;
    let rounded = (amount + 8) / bucket_width!();
    let wrong_adjustment = (amount + 7) / bucket_width!();
    let wrong_width = (amount + 9) / bucket_width!();
    let custom_result = (amount + 8) / custom_width!();
    let signed_result = (amount as i32 + 8) / bucket_width!();
    let shadowed_result = {
        macro_rules! bucket_width {
            () => { custom_dimension() };
        }
        (amount + 8) / bucket_width!()
    };
    let _ = (rounded, wrong_adjustment, wrong_width, custom_result, signed_result, shadowed_result);
}
