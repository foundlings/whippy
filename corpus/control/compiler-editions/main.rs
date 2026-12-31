#![allow(unused, clippy::into_iter_on_ref, clippy::empty_loop)]

fn main() {
    let array = [2_u8, 3];
    let _ = array.into_iter();
    let boxed = Vec::from([4_u8, 5]).into_boxed_slice();
    let _ = boxed.into_iter();
    println!("{0}", month = 5);
    let _ = main as usize;
    println!("{:p}", &main);
}

fn returns() -> core::ffi::c_void {
    loop {}
}
