#![warn(clippy::default_numeric_fallback)]
#![allow(dead_code)]
struct Named<T> { value: T }
struct Tuple<T>(T);
enum Choice<T> { Named { value: T }, Tuple(T) }
struct Fixed { value: i32 }
struct Bound<T: Into<i64>>(T);
type Alias = Named<i32>;
type Selected = Choice<i32>;
fn consume(_: Tuple<i32>) {}
fn main() {
    Named { value: 11 };
    let _ = Tuple(12.5);
    let _unused = Choice::Named { value: 13.5 };
    Choice::Tuple(14);
    Fixed { value: 15 };
    Alias { value: 16 };
    Selected::Tuple(17);
    Named::<i32> { value: 18 };
    Choice::<i32>::Tuple(19);
    Bound(20);
    Tuple(21_i32);
    let later = Named { value: 22 };
    let _: i32 = later.value;
    consume(Tuple(23));
    let _: Choice<i32> = Choice::Named { value: 24 };
}
