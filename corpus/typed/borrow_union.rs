#![warn(clippy::needless_borrow)]
use std::mem::ManuallyDrop as Guard;
#[derive(Clone, Copy)]
struct Point { height: u16 }
#[derive(Clone, Copy)]
struct Layer<T>(T);
impl<T> std::ops::Deref for Layer<T> {
    type Target = T;
    fn deref(&self) -> &T { &self.0 }
}
impl<T> std::ops::DerefMut for Layer<T> {
    fn deref_mut(&mut self) -> &mut T { &mut self.0 }
}
union Storage<T: Copy> { live: T }
fn main() {
    let point = Point { height: 5 };
    let mut guard = Storage { live: Guard::new(point) };
    let mut layered = Storage { live: Layer(Guard::new(point)) };
    let mut plain = Storage { live: Layer(point) };
    unsafe {
        let _ = &mut (&mut guard.live).height;
        let _ = &mut (&mut layered.live).height;
        let _ = &mut (&mut { guard.live }).height;
        let _ = &mut (&mut { layered.live }).height;
        #[deny(clippy::needless_borrow)]
        let _ = &mut (&mut plain.live).height;
        let _ = &mut (&mut { plain.live }).height;
    }
}
