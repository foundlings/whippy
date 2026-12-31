#![warn(clippy::unnecessary_result_map_or_else)]
#![allow(dead_code, clippy::let_and_return, clippy::needless_return)]

struct Wrapped<T>(T);

impl<T> Wrapped<T> {
    fn map_or_else<E, F, U>(self, _: E, success: F) -> U
    where
        E: FnOnce(()) -> U,
        F: FnOnce(T) -> U,
    {
        success(self.0)
    }
}

fn positives() {
    let direct: Result<i32, i32> = Ok(1);
    direct.map_or_else(|error| error, |value| value); // hit:direct.map_or_else

    let typed: Result<i32, i32> = Ok(2);
    typed.map_or_else(|error: i32| error, |value: i32| value); // hit:typed.map_or_else

    let temporary: Result<i32, i32> = Ok(3);
    temporary.map_or_else(|error| error, |value| { let forwarded = value; let forwarded_again = forwarded; forwarded_again }); // hit:temporary.map_or_else

    let tuple_temporary: Result<(i32, bool), (i32, bool)> = Ok((4, true));
    tuple_temporary.map_or_else(|error| error, |value| { let forwarded = value; let (number, flag) = forwarded; (number, flag) }); // hit:tuple_temporary.map_or_else

    let tuple: Result<(i32, bool), (i32, bool)> = Ok((5, false));
    tuple.map_or_else(|error| error, |(number, flag)| (number, flag)); // hit:tuple.map_or_else

    let returned: Result<i32, i32> = Ok(6);
    returned.map_or_else(|error| error, |value| { let forwarded = value; return forwarded; }); // hit:returned.map_or_else

    let returned_tuple: Result<(i32, bool), (i32, bool)> = Ok((7, true));
    returned_tuple.map_or_else(|error| error, |value| { let forwarded = value; let (number, flag) = forwarded; return (number, flag); }); // hit:returned_tuple.map_or_else
}

fn negative_controls() {
    let changed: Result<i32, i32> = Ok(8);
    changed.map_or_else(|error| error, |value| { let forwarded = value + 1; forwarded }); // clean:changed

    let shadowed: Result<i32, i32> = Ok(9);
    shadowed.map_or_else(|error| error, |value| { let forwarded = value; let forwarded = 10; forwarded }); // clean:shadowed

    let swapped: Result<(i32, i32), (i32, i32)> = Ok((11, 12));
    swapped.map_or_else(|error| error, |(first, second)| (second, first)); // clean:tuple-reordered

    let effect: Result<i32, i32> = Ok(13);
    let mut calls = 0;
    effect.map_or_else(|error| error, |value| { calls += 1; value }); // clean:side-effect

    let text = String::from("value");
    let coercion: Result<&String, &String> = Ok(&text);
    let _: &str = coercion.map_or_else(|error| error, |value| value); // clean:coercion

    let custom = Wrapped(14);
    custom.map_or_else(|_| 0, |value| value); // clean:same-name-method
}

#[allow(clippy::unnecessary_result_map_or_else)]
fn locally_allowed() {
    let result: Result<i32, i32> = Ok(15);
    result.map_or_else(|error| error, |value| value); // clean:allowed
}

#[expect(clippy::unnecessary_result_map_or_else)]
fn locally_expected() {
    let result: Result<i32, i32> = Ok(16);
    result.map_or_else(|error| error, |value| value); // clean:expected
}

fn main() {
    positives();
    negative_controls();
    locally_allowed();
    locally_expected();
}
