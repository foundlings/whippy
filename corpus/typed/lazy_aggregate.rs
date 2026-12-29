#![crate_type = "lib"]
#![warn(clippy::unnecessary_lazy_evaluations)]

pub fn tuple(value: Option<Option<(u8, bool)>>) -> Option<(u8, bool)> {
    value.unwrap_or_else(|| Some((1, true)))
}

pub fn empty() {
    let _ = None.get_or_insert_with(|| -> &[u16] { &[] });
}

pub mod custom {
    #[allow(non_snake_case)]
    pub fn Some(value: (u8, bool)) -> Option<(u8, bool)> {
        std::option::Option::Some(value)
    }
}

pub fn custom_constructor(value: Option<Option<(u8, bool)>>) -> Option<(u8, bool)> {
    value.unwrap_or_else(|| custom::Some((1, true)))
}

pub fn effect(value: Option<Option<(u8, bool)>>, next: impl FnOnce() -> u8) -> Option<(u8, bool)> {
    value.unwrap_or_else(|| Some((next(), true)))
}

pub struct Custom;

impl Custom {
    pub fn get_or_insert_with(&mut self, create: impl FnOnce() -> &'static [u16]) -> &'static [u16] {
        create()
    }
}

pub fn custom_receiver(value: &mut Custom) -> &'static [u16] {
    value.get_or_insert_with(|| -> &'static [u16] { &[] })
}
