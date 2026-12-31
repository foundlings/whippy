#![allow(dead_code)]

const STORED: u8 = 8;

fn computed() -> u8 {
    9
}

fn touch(items: &mut Vec<u8>) { items.reverse(); }

struct Custom;

impl Custom {
    fn push(&mut self, _item: u8) {}
}

fn main() {
    let mut values = Vec::<u8>::new();
    let before_loop = 2;
    for _ in 0..4 {
        values.push(before_loop); // hit
    }

    let mut values = Vec::<u8>::new();
    for _ in 0..4 {
        let inside_loop = 3;
        values.push(inside_loop); // hit
    }

    let mut values = Vec::<u8>::new();
    for _ in 0..4 {
        values.push(4); // hit
    }

    let mut values = Vec::<u8>::new();
    for _ in 0..4 {
        values.push(STORED); // hit
    }

    let mut values = Vec::<u8>::new();
    let from_constant = STORED;
    for _ in 0..4 {
        values.push(from_constant); // hit
    }

    #[clippy::msrv = "1.81"]
    fn older_msrv() {
        let mut values = Vec::<u8>::new();
        let from_constant = STORED;
        for _ in 0..4 {
            values.push(from_constant); // hit
        }
    }

    let mut values = Vec::<u8>::new();
    for index in 0..4 {
        values.push(index as u8); // quiet
    }

    let mut values = Vec::<u8>::new();
    let mut changed: u8 = 1;
    for _ in 0..4 {
        values.push(changed); // quiet
        changed += 1;
    }

    let mut values = Vec::<u8>::new();
    for _ in 0..4 {
        values.push(computed()); // quiet
    }

    let mut custom = Custom;
    for _ in 0..4 {
        custom.push(5); // quiet
    }

    let mut values = Vec::<u8>::new();
    for _ in 0..4 {
        values.push(5); // quiet
        touch(&mut values);
    }

    #[allow(clippy::same_item_push)]
    fn allowed() {
        let mut values = Vec::<u8>::new();
        let item = 6;
        for _ in 0..4 {
            values.push(item);
        }
    }

    #[expect(clippy::same_item_push)]
    fn expected() {
        let mut values = Vec::<u8>::new();
        let item = 6;
        for _ in 0..4 {
            values.push(item);
        }
    }
}
