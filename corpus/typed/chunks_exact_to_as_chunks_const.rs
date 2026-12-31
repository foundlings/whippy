#![warn(clippy::chunks_exact_to_as_chunks)]
#![allow(unused)]

const fn width<const W: usize>() -> usize { W }
fn dynamic<const W: usize>() -> usize { W }

fn split<const N: usize>(bytes: &mut [u8], runtime: usize) {
    let _ = bytes.chunks_exact(N); // hit
    let _ = bytes.chunks_exact_mut(width::<3>()); // hit
    let _ = bytes.chunks_exact(size_of::<u32>()); // hit
    let _ = bytes.chunks_exact(const { 3 }); // hit
    let _ = bytes.chunks_exact(unsafe { 5 }); // hit
    let _ = bytes.chunks_exact(2); // hit
    let _ = bytes.chunks_exact({ // hit
        const fn inner<const LENGTH: usize>() -> usize { LENGTH }
        inner::<6>()
    });
    let _ = bytes.chunks_exact(runtime);
    let _ = bytes.chunks_exact(N * 2);
    let _ = bytes.chunks_exact(dynamic::<4>());
    let _ = if runtime > 1 { bytes.chunks_exact(2) } else { bytes.chunks_exact(runtime) };
    let _ = match runtime { 0 => bytes.chunks_exact(3), _ => bytes.chunks_exact(runtime) };
}

#[clippy::msrv = "1.87"]
fn older(bytes: &[u8]) {
    let _ = bytes.chunks_exact(size_of::<u32>());
}

fn main() {}
