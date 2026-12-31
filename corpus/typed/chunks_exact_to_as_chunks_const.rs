#![warn(clippy::chunks_exact_to_as_chunks)]
#![allow(unused)]

fn main() {
    let slice = [1, 2, 3, 4, 5, 6, 7, 8];
    fn generic<const N: usize>(slice: &[u8]) {
        let _ = slice.chunks_exact(N);
    }
    let _ = slice.chunks_exact(size_of::<u32>());
    let _ = slice.chunks_exact(const { 1 });
    let _ = slice.chunks_exact(unsafe { 1 });
    const fn identity<const M: usize>() -> usize { M }
    let _ = slice.chunks_exact(identity::<5>());
    let runtime = 2;
    let _ = slice.chunks_exact(runtime);
    let _ = slice.chunks_exact(1 * 2);
    let _ = if true { slice.chunks_exact(5) } else { slice.chunks_exact(runtime) };
}
