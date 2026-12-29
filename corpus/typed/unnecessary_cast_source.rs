#![warn(clippy::unnecessary_cast)]

use std::primitive::u32 as RenamedU32;

type UserU32 = u32;

fn primitive() -> u32 {
    1
}

fn renamed_primitive() -> RenamedU32 {
    2
}

fn aliased_primitive() -> UserU32 {
    3
}

pub fn check() {
    let primitive_value = primitive();
    primitive_value as u32;

    let renamed_value = renamed_primitive();
    renamed_value as u32;

    let aliased_value = aliased_primitive();
    aliased_value as u32;

    let typed_alias: UserU32 = primitive();
    typed_alias as u32;
}
