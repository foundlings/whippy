#![warn(clippy::unnecessary_option_map_or_else)]
#![allow(dead_code, clippy::unnecessary_lazy_evaluations)]

fn custom_identity(value: i32) -> i32 {
    value
}

struct Wrapped<T>(T);

impl<T> Wrapped<T> {
    fn map_or_else<F, G, U>(self, fallback: F, _: G) -> U
    where
        F: FnOnce() -> U,
        G: FnOnce(T) -> U,
    {
        fallback()
    }
}

fn positives() {
    let direct = Some(3);
    direct.map_or_else(|| 0, |value| value); // hit:direct.map_or_else

    let typed = Some(4);
    typed.map_or_else(|| 0, |value: i32| value); // hit:typed.map_or_else

    let temporary = Some(5);
    temporary.map_or_else(|| 0, |value| { let forwarded = value; forwarded }); // hit:temporary.map_or_else

    let tuple_temporary = Some((6, true));
    tuple_temporary.map_or_else(|| (0, false), |value| { let forwarded = value; let (number, flag) = forwarded; (number, flag) }); // hit:tuple_temporary.map_or_else

    let standard = Some(7);
    standard.map_or_else(|| 0, std::convert::identity); // hit:standard.map_or_else

    let tuple = Some((8, false));
    tuple.map_or_else(|| (0, true), |(number, flag)| (number, flag)); // hit:tuple.map_or_else

    let returned = Some(9);
    returned.map_or_else(|| 0, |value| { let forwarded = value; return forwarded; }); // hit:returned.map_or_else

    let returned_tuple = Some((10, true));
    returned_tuple.map_or_else(|| (0, false), |value| { let forwarded = value; let (number, flag) = forwarded; return (number, flag); }); // hit:returned_tuple.map_or_else
}

fn negative_controls() {
    let changed = Some(11);
    changed.map_or_else(|| 0, |value| { let next = value + 1; next }); // clean:changed

    let shadowed = Some(18);
    shadowed.map_or_else(|| 0, |value| { let forwarded = value; let forwarded = 19; forwarded }); // clean:shadowed-temporary

    let swapped = Some((12, 13));
    swapped.map_or_else(|| (0, 1), |(first, second)| (second, first)); // clean:tuple-components-changed

    let side_effect = Some(13);
    let mut calls = 0;
    side_effect.map_or_else(|| 0, |value| { calls += 1; value }); // clean:side-effect

    let custom = Some(14);
    custom.map_or_else(|| 0, custom_identity); // clean:custom-identity

    let custom_method = Wrapped(15);
    custom_method.map_or_else(|| 0, |value| value); // clean:same-name-method

    let text = String::from("text");
    let reference = Some(&text);
    let _: &str = reference.map_or_else(|| &text, |value| value); // clean:coercion
}

#[allow(clippy::unnecessary_option_map_or_else)]
fn locally_allowed() {
    let option = Some(16);
    option.map_or_else(|| 0, |value| value); // clean:allowed
}

#[expect(clippy::unnecessary_option_map_or_else)]
fn locally_expected() {
    let option = Some(17);
    option.map_or_else(|| 0, |value| value); // clean:expected
}

fn main() {
    positives();
    negative_controls();
    locally_allowed();
    locally_expected();
}
