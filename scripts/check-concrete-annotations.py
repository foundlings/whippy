"""Compare redundant_type_annotations with the pinned driver and a warm reversal."""
from ordered_controls import reversal

LINT = "clippy::redundant_type_annotations"
SOURCE = """#![warn(clippy::redundant_type_annotations)]
struct Packet;
fn make()->Packet {Packet}
impl Packet {
    fn new()->Self {Self}
    fn flag(&self)->bool {true}
    fn borrow(&self)->&Self {self}
}
fn generic<T:Default>()->T {T::default()}
fn main(){
    let a:Packet=make();
    let b:Packet=Packet::new();
    let c:bool=a.flag();
    let d:&Packet=b.borrow();
    let e:String=String::new();
    let f:u16=5u16;
    let g:u16=u16::MAX;
    let h:bool=true;
    let i:&str="s";
    let j:&[u8;2]=b"hi";
    let k:u16=generic();
    let l:u16=5;
    type Alias=Packet;
    let alias:Alias=make();
    let a:[i32;2]=[1,2];
    macro_rules! gen_local { () => { let generated:bool=true; } }
    gen_local!();
    let m:&[u8]=b"hi";
}
"""


if __name__ == "__main__":
    changed = SOURCE.replace("let a:Packet=", "let a=").replace("let d:&Packet=", "let d=")
    reversal(LINT, SOURCE, range(11, 21), changed, (12, 13, 15, 16, 17, 18, 19, 20))
