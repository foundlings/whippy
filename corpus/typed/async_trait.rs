#![allow(unused)]
use async_trait::async_trait;

#[derive(Clone, Copy)]
pub struct Point(u8);

#[must_use]
pub fn important() -> u8 {
    1
}

pub enum Kind {
    A,
    B,
    C,
}

#[async_trait]
pub trait Work {
    async fn run(&self, value: u32, x: Option<u8>, point: Point, kind: Kind, b: bool) -> u8;
}

pub struct Worker;

#[async_trait]
impl Work for Worker {
    async fn run(&self, value: u32, x: Option<u8>, point: Point, kind: Kind, b: bool) -> u8 {
        let narrowed = value as u8;
        let sum = value + 1;
        let y = x.unwrap();
        let z = x.expect("present");
        if false {
            panic!("boom");
        }
        println!("p");
        drop(point);
        let _ = important();
        let q = point.clone();
        if b {
            if y > 0 {
                return 1;
            }
        }
        match kind {
            Kind::A => 1,
            Kind::B => 1,
            Kind::C => 2,
        }
    }
}

pub async fn plain(value: u32, x: Option<u8>, point: Point, kind: Kind, b: bool) -> u8 {
    let narrowed = value as u8;
    let sum = value + 1;
    let y = x.unwrap();
    let z = x.expect("present");
    if false {
        panic!("boom");
    }
    println!("p");
    drop(point);
    let _ = important();
    let q = point.clone();
    if b {
        if y > 0 {
            return 1;
        }
    }
    match kind {
        Kind::A => 1,
        Kind::B => 1,
        Kind::C => 2,
    }
}

pub struct Holder {
    value: u32,
    x: Option<u8>,
    point: Point,
    kind: Kind,
}

impl Holder {
    #[must_use]
    pub fn important(&self) -> u8 {
        1
    }
}

#[async_trait]
pub trait Held {
    async fn held(&self) -> u8;
    fn sync(&self) -> u8;
}

#[async_trait]
impl Held for Holder {
    fn sync(&self) -> u8 {
        self.value as u8
    }

    async fn held(&self) -> u8 {
        let narrowed = self.value as u8;
        let parenthesised = (self.value) as u16;
        let twice = (self.value as u64) as u8;
        let address = &self.value as *const u32;
        let y = self.x.unwrap();
        let z = self.x.expect("present");
        let _ = self.important();
        let q = self.point.clone();
        drop(self.point);
        let held = self as &Holder;
        match self.kind {
            Kind::A => 1,
            Kind::B => 1,
            Kind::C => 2,
        }
    }
}

impl Holder {
    pub async fn inherent(&self) -> u8 {
        let narrowed = self.value as u8;
        let parenthesised = (self.value) as u16;
        let twice = (self.value as u64) as u8;
        let address = &self.value as *const u32;
        let y = self.x.unwrap();
        let z = self.x.expect("present");
        let _ = self.important();
        let q = self.point.clone();
        drop(self.point);
        let held = self as &Holder;
        match self.kind {
            Kind::A => 1,
            Kind::B => 1,
            Kind::C => 2,
        }
    }
}
