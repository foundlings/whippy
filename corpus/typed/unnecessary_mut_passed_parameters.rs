#![warn(clippy::unnecessary_mut_passed)]
#![allow(dead_code, unused_mut, clippy::needless_borrow, clippy::double_parens)]

struct Reader;

impl Reader {
    fn idle(&self) {}
    fn read(&self, _: &i32) {}
    fn mutate_receiver(&mut self) {}
    fn take_mutable(&self, _: &mut i32) {}
    fn take_raw_mutable(&self, _: *mut i32) {}
}

struct Other;

impl Other {
    fn idle(&mut self) {}
    fn read(&mut self, _: &mut i32) {}
}

fn typed_parameter(mut reader: Reader, mut value: i32) {
    (&mut reader).idle(); // hit:(&mut reader)
    (&mut reader).read(&mut value); // hit:(&mut reader)|&mut value
    (&mut reader).read((&mut value)); // hit:(&mut reader)|(&mut value)
    reader.read((&mut value)); // hit:(&mut value)
}

fn negative_controls(mut reader: Reader, mut other: Other, mut value: i32) {
    reader.mutate_receiver(); // clean:mutable-receiver
    reader.take_mutable(&mut value); // clean:mutable-argument
    reader.take_raw_mutable(&mut value); // clean:raw-mutable-pointer
    reader.read(&value); // clean:shared-input
    other.read(&mut value); // clean:other-same-name
    let mut reader = Other;
    reader.read(&mut value); // clean:parameter-shadowed
}

#[allow(clippy::unnecessary_mut_passed)]
fn locally_allowed(mut reader: Reader) {
    (&mut reader).idle(); // clean:allowed
}

#[expect(clippy::unnecessary_mut_passed)]
fn locally_expected(mut reader: Reader) {
    (&mut reader).idle(); // clean:expected
}

fn destructured(reader: Reader, mut value: i32) {
    let (mut reader,) = (Other,);
    reader.read(&mut value); // clean:tuple-shadowed
}

fn main() {}
