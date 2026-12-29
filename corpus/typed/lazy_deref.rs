#![crate_type = "lib"]
#![warn(clippy::unnecessary_lazy_evaluations)]

pub fn builtins<'a>(option: Option<u16>, shared: &'a u16, boxed: &'a Box<u16>) -> [u16; 2] {
    [option.unwrap_or_else(|| *shared), option.unwrap_or_else(|| **boxed)]
}

pub fn borrows<'a>(option: &'a Option<u16>, shared: &'a u16, boxed: &'a Box<u16>) -> [&'a u16; 2] {
    [option.as_ref().unwrap_or_else(|| &shared), option.as_ref().unwrap_or_else(|| &boxed)]
}

pub struct Custom(u16);

impl std::ops::Deref for Custom {
    type Target = u16;

    fn deref(&self) -> &Self::Target {
        &self.0
    }
}

pub fn overloaded(option: Option<u16>, custom: Custom) -> u16 {
    option.unwrap_or_else(|| *custom)
}

pub fn overloaded_coercion<'a>(option: &'a Option<u16>, custom: &'a Custom) -> &'a u16 {
    option.as_ref().unwrap_or_else(|| &custom)
}

/// # Safety
/// The pointer must be valid to read if the option is empty.
pub unsafe fn raw(option: Option<u16>, pointer: *const u16) -> u16 {
    option.unwrap_or_else(|| unsafe { *pointer })
}

pub struct CustomOption;

impl CustomOption {
    pub fn unwrap_or_else(self, fallback: impl FnOnce() -> u16) -> u16 {
        fallback()
    }
}

pub fn custom_method(option: CustomOption, shared: &u16) -> u16 {
    option.unwrap_or_else(|| *shared)
}
