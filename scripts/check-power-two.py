from ordered_controls import reversal

LINT = "clippy::manual_is_power_of_two"

SOURCE = '''#![warn(clippy::manual_is_power_of_two)]
#![expect(clippy::precedence)]

fn controls(bits: u64, other: u64, b: i64, i: i32) {
    let _ = bits.count_ones() == 1;
    let _ = u64::count_ones(bits) == 1;
    let _ = bits & (bits - 1) == 0;
    let _ = 1 == bits.count_ones();
    let _ = (bits - 1) & bits == 0;
    let _ = 0 == bits & (bits - 1);
    let _ = 0 == (bits - 1) & bits;
    let _ = i as u32 & (i as u32 - 1) == 0;

    let _ = b.count_ones() == 1;
    let _ = b & (b - 1) == 0;
    let _ = bits.count_ones() == 2;
    let _ = bits & (bits - 2) == 0;
    let _ = bits & (other - 1) == 0;
}

macro_rules! expanded {
    ($bits:expr) => { $bits & ($bits - 1) };
}

fn macro_controls(bits: u64) {
    let _ = expanded!(bits) == 0;
}

#[clippy::msrv = "1.31"]
const fn low_msrv(bits: u32) -> bool {
    bits & (bits - 1) == 0
}

#[clippy::msrv = "1.32"]
const fn high_msrv(bits: u32) -> bool {
    bits & (bits - 1) == 0
}
fn main() {}
'''

if __name__ == "__main__":
    changed = SOURCE.replace("bits.count_ones() == 1", "bits.is_power_of_two()", 1)
    lines = (5, 6, 7, 8, 9, 10, 11, 12, 36)
    reversal(LINT, SOURCE, lines, changed, lines[1:], applicability="MachineApplicable")
