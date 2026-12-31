#![warn(clippy::unchecked_time_subtraction)]
#![allow(dead_code)]

use std::ops::Sub as _;
use std::time::{Duration, Instant};

macro_rules! duration {
    () => { Duration::from_secs(1) };
}

macro_rules! subtract {
    ($left:expr, $right:expr) => { $left - $right };
}

#[clippy::msrv = "1.34"]
fn main_cases() {
    let earlier = Instant::now();
    let later = Instant::now();
    let duration = Duration::from_secs(3);
    let first = Duration::from_secs(5);
    let second = Duration::from_secs(3);

    let _ = earlier - duration; // hit:instant_duration_variable
    let _ = Instant::now() - Duration::from_secs(5); // hit:instant_duration_constructor
    let _ = later - Duration::from_secs(5); // hit:instant_duration_value
    let _ = Instant::now() - duration; // hit:instant_duration_now
    let _ = first - second; // hit:duration_variables
    let _ = second - first; // hit:duration_reverse
    let _ = 2 * first - second; // hit:duration_computed_left

    Duration::ZERO.sub(Duration::MAX); // hit:standard_sub_method
    let _ = Duration::ZERO.sub(duration!()); // hit:method_macro_operand
    let _ = Duration::ZERO - Duration::MAX; // hit:zero_max
    let _ = Duration::ZERO - duration!(); // hit:macro_operand
    let _ = subtract!(Duration::ZERO, Duration::MAX); // clean:generated_operator

    let _ = Duration::from_secs(10) - Duration::from_secs(5); // clean:safe_secs
    let _ = Duration::new(10_000, 0) - Duration::from_secs(1); // clean:safe_new
    let _ = Duration::from_nanos_u128(1_000) - Duration::from_nanos(100); // clean:safe_nanos
    let _ = Duration::from_secs_f32(1.5) - Duration::from_secs_f64(0.5); // clean:safe_float
    let _ = Duration::from_mins(70) - Duration::from_hours(1); // clean:safe_minutes
    let _ = later - earlier; // clean:instant_pair
}

struct Lookalike(u64);

impl std::ops::Sub for Lookalike {
    type Output = Self;

    fn sub(self, rhs: Self) -> Self::Output {
        Self(self.0 - rhs.0)
    }
}

struct Other;

impl Other {
    fn sub(&self, _duration: Duration) {}
}

fn unrelated_operations() {
    let _ = Lookalike(5) - Lookalike(2); // clean:custom_sub
    Other.sub(Duration::ZERO); // clean:unrelated_sub_method
}

#[clippy::msrv = "1.33"]
fn below_msrv(left: Instant, duration: Duration) {
    let _ = left - duration; // clean:below_msrv
}

#[allow(clippy::unchecked_time_subtraction)]
fn locally_allowed(left: Instant, duration: Duration) {
    let _ = left - duration; // clean:local_allow
}

fn main() {}
