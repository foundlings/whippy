#![allow(dead_code)]

const NAN: f32 = 0.0;

fn compare(left_f32: f32, right_f32: f32, left_f64: f64, right_f64: f64) {
    left_f32 == f32::NAN; // hit
    f64::NAN != right_f64; // hit
    left_f32 < f32::NAN; // hit
    f32::NAN <= right_f32; // hit
    left_f64 > f64::NAN; // hit
    f64::NAN >= right_f64; // hit
    f32::NAN == left_f32; // hit
    right_f64 != f64::NAN; // hit
    f64::NAN < right_f64; // hit
    left_f32 <= f32::NAN; // hit
    f64::NAN > left_f64; // hit
    right_f64 >= f64::NAN; // hit
    &(left_f32) == &(f32::NAN); // hit
    (&f64::NAN) != (&right_f64); // hit

    left_f32 == f32::INFINITY; // quiet
    left_f32 == 0.0; // quiet
    left_f32.is_nan(); // quiet
    left_f32 == NAN; // quiet
    let stored = f32::NAN;
    left_f32 == stored; // quiet
    #[allow(deprecated)]
    {
        left_f32 == std::f32::NAN; // quiet
    }
}

#[allow(invalid_nan_comparisons)]
fn allowed(value: f32) {
    value == f32::NAN;
}

#[expect(invalid_nan_comparisons)]
fn expected(value: f64) {
    f64::NAN != value;
}

fn main() {
    compare(0.0, 1.0, 2.0, 3.0);
}
