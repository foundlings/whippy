#![allow(dead_code,unused_comparisons,clippy::all)]
#![warn(clippy::bad_bit_mask, clippy::ineffective_bit_mask)]
struct Custom;
impl std::ops::BitAnd<u32> for Custom { type Output=u32; fn bitand(self,_:u32)->u32 { 9 } }
const MASK:u32=3;
fn use_it(x:u32, other:u32, y:i16, small:u8){
 let _ = x & MASK == 4;
 let _ = 4 == (MASK & x);
 let _ = x & 2 != 3;
 let _ = 1 == (x | 4);
 let _ = x | 2 <= 7;
 let _ = 8 > 2 ^ x;
 let _ = y & 3 == 4;
 let _ = (x & (4 | 2)) == (1 ^ 8);
 let _ = x & 2 == other;
 let _ = Custom & 0 == 1;
 let _ = small & 0xf0 == 0x11 << 4;
 let _ = small & 0xf0 == 0x12 << 4;
 let _ = 3 & 2 == 1;
 let _ = x & 0 == 0;
 let _ = 4 > x | 0;
 let t = 3;
 let _ = x & t == 4;
}
#[allow(clippy::bad_bit_mask,clippy::ineffective_bit_mask)]
fn off(x:u8){let _ = x & 2 == 1; let _ = x | 1 < 4;}
#[deny(clippy::bad_bit_mask,clippy::ineffective_bit_mask)]
fn on(x:u8){let _ = x & 2 == 1; let _ = x | 1 < 4;}
fn main(){}
