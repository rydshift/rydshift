//! Covers: fixtures::renamed_opaque_parameters.
//! A trait method generic over types of its own that returns a future, whose default awaits each
//! item, and an impl for a wrapper that forwards it under other names for those types.

use std::fmt::Debug;
use std::future::Future;
use std::ops::Deref;
use std::pin::pin;
use std::task::{Context, Poll, Waker};

fn block_on<Fut: Future>(future: Fut) -> Fut::Output {
    let mut future = pin!(future);
    let mut context = Context::from_waker(Waker::noop());
    loop {
        if let Poll::Ready(value) = future.as_mut().poll(&mut context) {
            return value;
        }
    }
}

trait Accessor {
    type Id: Copy + Debug;

    fn set(&mut self, id: Self::Id, neighbors: &[Self::Id]) -> impl Future<Output = ()>;

    fn set_bulk<Iter, Target>(&mut self, iter: Iter) -> impl Future<Output = usize>
    where
        Iter: Iterator<Item = (Self::Id, Target)>,
        Target: Deref<Target = [Self::Id]>,
    {
        async move {
            let mut count = 0_usize;
            for (id, neighbors) in iter {
                self.set(id, neighbors.deref()).await;
                count = count.saturating_add(1);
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

struct Wrapped<'graph, Inner>(&'graph mut Inner);

impl<Inner: Accessor> Accessor for Wrapped<'_, Inner> {
    type Id = Inner::Id;

    fn set(&mut self, id: Self::Id, neighbors: &[Self::Id]) -> impl Future<Output = ()> {
        self.0.set(id, neighbors)
    }

    fn set_bulk<Iter, Renamed>(&mut self, iter: Iter) -> impl Future<Output = usize>
    where
        Iter: Iterator<Item = (Self::Id, Renamed)>,
        Renamed: Deref<Target = [Self::Id]>,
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
