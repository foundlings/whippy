#![warn(clippy::unchecked_time_subtraction)]
#![allow(dead_code)]

use std::time::{Duration, Instant};

fn chained_subtractions(duration_one: Duration, duration_two: Duration, instant: Instant) {
    let duration_three = Duration::from_secs(1);
    let _ = duration_one - duration_two - duration_three; // hit:duration_chain*2
    let _ = instant - duration_two - duration_three; // hit:instant_chain*2
}

fn known_underflow() {
    let _ = Duration::from_millis(1) - Duration::from_millis(2); // hit:underflow_millis
    let _ = Duration::from_millis(1) - Duration::from_mins(2); // hit:underflow_minutes
    let _ = Duration::from_nanos(1) - Duration::from_secs(1); // hit:underflow_nanos
}

fn main() {}
