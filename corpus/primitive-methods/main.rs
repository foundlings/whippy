#![warn(clippy::disallowed_methods)]
struct Local;
impl Local { fn clamp(self, _: f32, _: f32) {} }
trait Other { fn count_ones(self) -> u32; }
impl Other for u32 { fn count_ones(self) -> u32 { 0 } }
fn main() {
    let _ = 1f32.clamp(0., 2.);
    let _ = f32::clamp(1., 0., 2.);
    let _ = Box::new(f32::clamp);
    let mut data = vec![2, 1];
    data.sort_unstable();
    let _ = " a ".trim();
    #[deny(clippy::disallowed_methods)]
    let _ = 4u32.count_ones();
    let _ = 4u64.count_ones();
    let _ = 1f64.clamp(0., 2.);
    Local.clamp(0., 2.);
    let _ = Other::count_ones(1u32);
    #[allow(clippy::disallowed_methods)]
    let _ = 3u32.count_ones();
}
