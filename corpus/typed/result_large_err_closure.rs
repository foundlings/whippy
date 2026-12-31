#![warn(clippy::result_large_err)]

pub fn large_closure() {
    let closure = || -> Result<(), [u8; 512]> { // lint
        Ok(())
    };
    let _ = closure;
}

pub fn small_closure() {
    let closure = || -> Result<(), u128> { // quiet: error layout is below threshold
        Ok(())
    };
    let _ = closure;
}

mod shadowed {
    enum Result<T, E> {
        Ok(T),
        Err(E),
    }

    pub fn local_result_closure() {
        let closure = || -> Result<(), [u8; 512]> { // quiet: local Result shadows std::result::Result
            Result::Ok(())
        };
        let _ = closure;
    }
}

fn main() {
    large_closure();
    small_closure();
    shadowed::local_result_closure();
}
