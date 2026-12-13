//! A `&mut` of a function handed to generic code that takes it as a function: kept in a struct,
//! given back, put in a vector the caller lends, borrowed again, and written to meanwhile.

use std::mem;

struct Called<F> {
    call: F,
    times: u32,
}

impl<F: FnMut(u32) -> u32> Called<F> {
    fn new(call: F) -> Self {
        Called { call, times: 0 }
    }

    fn twice(&mut self) -> u32 {
        self.times += 2;
        (self.call)(1) + (self.call)(2)
    }

    fn relayed(&mut self) -> u32 {
        let mut inner = Called::new(&mut self.call);
        let first = inner.twice();
        let mut deeper = Called {
            call: &mut inner.call,
            times: 5,
        };
        first + deeper.twice() + deeper.times
    }

    fn mapped(&mut self, items: &[u32]) -> Vec<u32> {
        items.iter().copied().map(&mut self.call).collect()
    }

    fn finish(mut self) -> (u32, F) {
        (self.twice(), self.call)
    }
}

fn given_back<F: FnMut(u32) -> u32>(mut call: F) -> F {
    call(10);
    call
}

fn called<F: FnMut(u32) -> u32>(mut call: F) -> u32 {
    call(3) + call(4)
}

fn lent<F: FnMut(u32) -> u32>(call: &mut F) -> u32 {
    call(5) + called(&mut *call) + called(call)
}

fn kept<F: FnMut(u32) -> u32>(call: F, into: &mut Vec<F>) -> usize {
    into.push(call);
    into.iter_mut().map(|call| call(7)).count()
}

fn every<F: FnMut(u32) -> u32>(calls: Vec<F>) -> Vec<u32> {
    calls.into_iter().map(called).collect()
}

fn doubled(value: u32) -> u32 {
    value * 2
}

fn tripled(value: u32) -> u32 {
    value * 3
}

pub fn main() {
    let mut total = 0;
    let mut add = |value| {
        total += value;
        total
    };
    let mut held = Called::new(&mut add);
    println!("{} {} {}", held.twice(), held.relayed(), held.times);
    println!("{:?}", held.mapped(&[1, 2]));
    let (last, back) = held.finish();
    println!("{last} {}", back(100));
    println!("{}", given_back(&mut add)(1));
    println!("{}", lent(&mut &mut add));
    println!("{}", lent(&mut add));
    let mut calls = Vec::new();
    println!("{}", kept(&mut add, &mut calls));
    if let Some(call) = calls.first_mut() {
        println!("{}", call(1));
    }
    println!("{:?}", every(calls));
    println!("{total}");

    let mut place: fn(u32) -> u32 = doubled;
    let mut held = Called::new(&mut place);
    println!("{}", held.twice());
    *held.call = tripled;
    println!("{}", held.twice());
    let old = mem::replace(&mut place, doubled);
    println!("{} {}", old(5), place(5));

    let mut boxed: Box<dyn FnMut(u32) -> u32> = Box::new(move |value| value + 1);
    let mut held = Called {
        call: &mut boxed,
        times: 0,
    };
    println!("{} {}", held.twice(), held.relayed());
    println!("{}", boxed(1));
}
