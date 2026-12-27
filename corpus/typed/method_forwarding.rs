#![warn(clippy::redundant_closure_for_method_calls)]
#![allow(dead_code)]

struct Counter(u32);
impl Counter {
    fn take(self) -> u32 { self.0 }
    fn read(&self) -> u32 { self.0 }
    fn clear(&mut self) { self.0 = 0; }
    fn increase(&mut self, amount: u32) { self.0 += amount; }
    unsafe fn unchecked(self) -> u32 { self.0 }

    #[track_caller]
    fn track(self) -> u32 { self.0 }
}

trait Measure {
    fn measure(self) -> u32;
}
impl Measure for Counter {
    fn measure(self) -> u32 { self.0 }
}

fn apply(callback: impl FnOnce(Counter) -> u32) -> u32 { callback(Counter(6)) }

fn direct() {
    let _ = apply(|value| value.take());
    let _ = Some(Counter(1)).map(|value| value.measure());
    let mut counter = Counter(2);
    let _ = Some(&counter).map(|value| value.read());
    let _ = Some(&mut counter).map(|value| value.clear());
    let _ = Some("7").map(|value| value.parse::<i16>());
}

fn retained() {
    let mut counter = Counter(3);
    let _ = Some(Counter(4)).map(|value| value.read());
    let _ = Some(&&counter).map(|value| value.read());
    let _ = Some(&mut counter).map(|value| value.read());
    let _ = Some(Box::new(Counter(5))).map(|value| value.read());
    let _ = Some(()).map(|_| counter.read());
    let _ = Some(&mut counter).map(|value| value.increase(1));
    let _ = unsafe { Some(Counter(6)).map(|value| value.unchecked()) };
    let _ = Some(Counter(7)).map(|value| value.track());
    let _ = Some(Counter(8)).map(|value| { let _old = value.read(); value.take() });
    let _stored = |value: Counter| value.take();
}

#[allow(clippy::redundant_closure_for_method_calls)]
fn allowed() {
    let _ = apply(|value| value.take());
}

#[deny(clippy::redundant_closure_for_method_calls)]
fn denied() {
    let _ = apply(|value| value.take());
}

fn main() {}
