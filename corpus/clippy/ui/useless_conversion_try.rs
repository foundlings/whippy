#![deny(clippy::useless_conversion)]
#![expect(clippy::unnecessary_fallible_conversions)]

use std::convert::{TryFrom, TryInto};

fn generic_identity<T: Copy>(value: T) -> T {
    let _ = T::try_from(value).unwrap();
    //~^ useless_conversion
    value.try_into().unwrap()
    //~^ useless_conversion
}

fn generic_distinct<T: Copy, U: TryFrom<T>>(value: T) -> Result<U, U::Error> {
    U::try_from(value)
}

fn fallible_identity(value: String) -> Result<String, std::convert::Infallible> {
    let _ = String::try_from(value.clone()).unwrap();
    //~^ useless_conversion
    let _: String = TryFrom::try_from(value.clone()).unwrap();
    //~^ useless_conversion
    let _: String = value.clone().try_into().unwrap();
    //~^ useless_conversion
    let _: String = TryInto::<String>::try_into(value.clone()).unwrap();
    //~^ useless_conversion
    let _: String = format!("{}", value).try_into().unwrap();
    //~^ useless_conversion
    match value.try_into() {
        //~^ useless_conversion
        Ok(value) => Ok(value),
        Err(never) => match never {},
    }
}

fn alias_is_excluded(value: String) {
    let _ = LocalAlias::try_from(value).unwrap();
}

type LocalAlias = String;

struct Token(String);

impl Token {
    fn try_from(value: String) -> Self {
        Self(value)
    }
}

trait TryFromText {
    fn try_from(value: String) -> Self;
}

impl TryFromText for Token {
    fn try_from(value: String) -> Self {
        Self(value)
    }
}

fn custom_lookalikes(value: String) {
    let _ = Token::try_from(value.clone());
    let _ = <Token as TryFromText>::try_from(value);
}

fn concrete_distinct(value: i64) -> Result<i32, std::num::TryFromIntError> {
    i32::try_from(value)
}

#[allow(clippy::useless_conversion)]
fn locally_suppressed(value: String) -> Result<String, std::convert::Infallible> {
    String::try_from(value)
}

fn main() {
    let _ = generic_identity(1u8);
    let _ = generic_distinct::<u8, u16>(1u8);
    let _ = fallible_identity(String::new());
    alias_is_excluded(String::new());
    custom_lookalikes(String::new());
    let _ = concrete_distinct(1);
    let _ = locally_suppressed(String::new());
}
