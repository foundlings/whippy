#![crate_type = "lib"]
#![warn(clippy::question_mark)]

pub fn extract(input: Result<String, u8>) -> Result<usize, u8> {
    let item = match input {
        Ok(value) => value,
        Err(error) => return Err(error),
    };
    Ok(item.len())
}

pub fn reversed(input: Result<u8, String>) -> Result<(), String> {
    match input {
        Err(error) => return Err(error),
        Ok(value) => value,
    };
    Ok(())
}

pub fn fallback(input: Result<u8, String>, fallback: String) -> Result<u8, String> {
    let item = match input {
        Ok(value) => value,
        Err(_) => return Err(fallback),
    };
    Ok(item)
}

pub fn different_error(input: Result<u8, u8>, outer: u8) -> Result<u8, u8> {
    let item = match input {
        Ok(value) => value,
        Err(_error) => return Err(outer),
    };
    Ok(item)
}

pub fn guarded(input: Result<u8, u8>) -> Result<u8, u8> {
    let item = match input {
        Ok(value) if value > 0 => value,
        _ => return Err(0),
    };
    Ok(item)
}

pub fn third_arm(input: Result<u8, u8>) -> Result<u8, u8> {
    let item = match input {
        Ok(0) => return Err(0),
        Ok(value) => value,
        Err(error) => return Err(error),
    };
    Ok(item)
}

pub enum Custom<T, E> {
    Ok(T),
    Err(E),
}

pub fn custom(input: Custom<u8, u8>) -> Result<u8, u8> {
    let item = match input {
        Custom::Ok(value) => value,
        Custom::Err(error) => return Err(error),
    };
    Ok(item)
}

pub fn closure_outputs() {
    let _implicit = |input: Result<u8, ()>| {
        let value = match input {
            Ok(value) => value,
            Err(error) => return Err(error),
        };
        Ok(value)
    };
    let _inferred = |input: Result<u8, ()>| -> Result<u8, _> {
        let value = match input {
            Ok(value) => value,
            Err(error) => return Err(error),
        };
        Ok(value)
    };
}
