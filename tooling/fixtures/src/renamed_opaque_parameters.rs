//! A trait method generic over types of its own that returns a future, whose default awaits each
//! item, and an impl for a wrapper that forwards it under other names for those types. The impl's
//! opaque return type takes the trait's names for the parameters the impl's method names its own,
//! so what the wrapper's call needs of them is the trait's by place.

use std::future::Future;
use std::ops::Deref;
use std::pin::pin;
use std::task::{Context, Poll, Waker};

fn block_on<F: Future>(future: F) -> F::Output {
    let mut future = pin!(future);
    let mut context = Context::from_waker(Waker::noop());
    loop {
        if let Poll::Ready(value) = future.as_mut().poll(&mut context) {
            return value;
        }
    }
}

trait Accessor {
    type Id: Copy + std::fmt::Debug;

    fn set(&mut self, id: Self::Id, neighbors: &[Self::Id]) -> impl Future<Output = ()>;

    fn set_bulk<I, T>(&mut self, iter: I) -> impl Future<Output = usize>
    where
        I: Iterator<Item = (Self::Id, T)>,
        T: Deref<Target = [Self::Id]>,
    {
        async move {
            let mut count = 0;
            for (id, neighbors) in iter {
                self.set(id, neighbors.deref()).await;
                count += 1;
            }
            count
        }
    }
}

struct Graph {
    edges: Vec<(u32, Vec<u32>)>,
}

impl Accessor for Graph {
    type Id = u32;

    async fn set(&mut self, id: u32, neighbors: &[u32]) {
        self.edges.push((id, neighbors.to_vec()));
    }
}

struct Wrapped<'a, A>(&'a mut A);

impl<A: Accessor> Accessor for Wrapped<'_, A> {
    type Id = A::Id;

    fn set(&mut self, id: Self::Id, neighbors: &[Self::Id]) -> impl Future<Output = ()> {
        self.0.set(id, neighbors)
    }

    fn set_bulk<I, U>(&mut self, iter: I) -> impl Future<Output = usize>
    where
        I: Iterator<Item = (Self::Id, U)>,
        U: Deref<Target = [Self::Id]>,
    {
        self.0.set_bulk(iter)
    }
}

pub fn main() {
    let mut graph = Graph { edges: Vec::new() };
    let rows = vec![(1_u32, vec![2_u32, 3]), (2, vec![1]), (3, Vec::new())];
    let count = block_on(Wrapped(&mut graph).set_bulk(rows.into_iter()));
    println!("set {count}");
    let boxed: Vec<(u32, Box<[u32]>)> = vec![(4, Box::new([1, 2])), (5, Box::new([4]))];
    let count = block_on(Wrapped(&mut Wrapped(&mut graph)).set_bulk(boxed.into_iter()));
    println!("set {count}");
    for (id, neighbors) in &graph.edges {
        println!("{id} -> {neighbors:?}");
    }
}
