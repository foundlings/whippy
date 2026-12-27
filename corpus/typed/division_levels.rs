fn main() {
    let _ = 7_u32 / 3;
    #[warn(clippy::integer_division)]
    let _ = 7_u32 / 3;
}
