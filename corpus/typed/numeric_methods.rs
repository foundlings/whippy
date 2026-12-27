#![warn(clippy::default_numeric_fallback)]
struct Sink<T>(T);
impl<T> Sink<T> {
    fn send<U>(&self, _: U) {}
    fn push<U>(&mut self, _: U) {}
    fn fixed(&self, _: i32) {}
    fn same(&self, _: T) {}
    fn bounded<U: Into<i64>>(&self, _: U) {}
    fn echo<U>(&self, value: U) -> U { value }
}
fn main() {
    let mut sink = Sink(0_i32);
    sink.send(11);
    sink.push(12.5);
    sink.fixed(13);
    sink.same(14);
    sink.send::<i32>(15);
    sink.bounded(16);
    sink.send(17_i32);
    let _: i32 = sink.echo(18);
}
