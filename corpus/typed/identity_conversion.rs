#![warn(clippy::useless_conversion)]
#![allow(dead_code)]

fn primitives(value: u16) {
    let _ = u16::from(value);
    let _: u16 = From::from(value);
    let _: u16 = value.into();
    let _ = u32::from(value);
    let _: u32 = From::from(value);
    let _: u32 = value.into();
}

fn generic<T: Copy>(value: T, wrapped: Option<T>) -> T {
    let _ = T::from(value);
    let _: Option<T> = wrapped.into();
    value.into()
}

fn different_generic<T: Into<U>, U>(value: T) -> U {
    value.into()
}

#[derive(Clone, Copy)]
struct Packet<const CODE: u8>;

impl From<Packet<1>> for Packet<2> {
    fn from(_: Packet<1>) -> Self {
        Self
    }
}

fn constants(packet: Packet<1>) {
    let _ = Packet::<1>::from(packet);
    let _: Packet<1> = packet.into();
    let _ = Packet::<2>::from(packet);
    let _: Packet<2> = packet.into();
}

fn aliases(value: u16) {
    type Word = u16;
    let _ = Word::from(value);
    let _: Word = value.into();
}

struct Local;
impl Local {
    fn from(value: Self) -> Self {
        value
    }

    fn into(self) -> Self {
        self
    }
}

fn lookalikes() {
    let _ = Local::from(Local);
    let _ = Local.into();
    let from: fn(u8) -> u8 = From::from;
    let _ = from(1);
}

fn macro_inputs() {
    let _ = String::from(format!("{}", 7));
    let _: String = format!("{}", 7).into();
    macro_rules! generated {
        () => { u16::from(1_u16) };
    }
    let _ = generated!();
}

#[allow(clippy::useless_conversion)]
fn allowed(value: u16) -> u16 {
    let _ = u16::from(value);
    value.into()
}

fn main() {}

fn bracketed_alias(value: u16) {
    type Word = u16;
    let _ = <Word>::from(value);
}

mod other_trait {
    trait From {
        fn from(value: u16) -> u16;
    }

    impl From for u16 {
        fn from(value: u16) -> u16 {
            value.wrapping_add(1)
        }
    }

    fn call(value: u16) -> u16 {
        <u16 as From>::from(value)
    }
}
