//! Places of an associated type generic over a parameter of its own that a forwarded requirement
//! gives back as a `&mut`, of what it is handed or of the impl's own value, changed through it as
//! the other side holds them: a vector and a deque of a struct of the crate's pushed to, an element
//! assigned, cleared, and changed and then a panic caught, the changes kept as it unwinds; the
//! whole struct, a field and the whole value assigned; the vector given inside a tuple and an
//! option; and the impl's own vector, which the impl reads afterwards.

use std::collections::VecDeque;
use std::fmt::Debug;
use std::panic::{AssertUnwindSafe, catch_unwind};

#[derive(Debug)]
struct Shelf<P>(Vec<P>, u8, VecDeque<P>);

trait Stocked: Debug {
    type Part: Debug + Clone;

    fn part(&self, mark: u8) -> Self::Part;

    fn items<'shelf>(&self, shelf: &'shelf mut Shelf<Self::Part>) -> &'shelf mut Vec<Self::Part>;

    fn queue<'shelf>(
        &self,
        shelf: &'shelf mut Shelf<Self::Part>,
    ) -> &'shelf mut VecDeque<Self::Part>;

    fn shelf<'shelf>(&self, shelf: &'shelf mut Shelf<Self::Part>) -> &'shelf mut Shelf<Self::Part>;

    fn split<'shelf>(
        &self,
        shelf: &'shelf mut Shelf<Self::Part>,
    ) -> (&'shelf mut Vec<Self::Part>, &'shelf mut u8);

    fn filled<'shelf>(
        &self,
        shelf: &'shelf mut Shelf<Self::Part>,
    ) -> Option<&'shelf mut Vec<Self::Part>>;

    fn own(&mut self) -> &mut Vec<Self::Part>;

    fn counted(&self) -> String;
}

trait Stocker {
    type Held<V>: Stocked
    where
        V: Debug + Clone + Default;

    fn hold<V: Debug + Clone + Default>(&self, value: V) -> Self::Held<V>;
}

#[derive(Debug)]
struct Stock<V>(V, Vec<(V, u8)>);

impl<V: Debug + Clone + Default> Stocked for Stock<V> {
    type Part = (V, u8);

    fn part(&self, mark: u8) -> (V, u8) {
        (self.0.clone(), mark)
    }

    fn items<'shelf>(&self, shelf: &'shelf mut Shelf<(V, u8)>) -> &'shelf mut Vec<(V, u8)> {
        &mut shelf.0
    }

    fn queue<'shelf>(&self, shelf: &'shelf mut Shelf<(V, u8)>) -> &'shelf mut VecDeque<(V, u8)> {
        &mut shelf.2
    }

    fn shelf<'shelf>(&self, shelf: &'shelf mut Shelf<(V, u8)>) -> &'shelf mut Shelf<(V, u8)> {
        shelf
    }

    fn split<'shelf>(
        &self,
        shelf: &'shelf mut Shelf<(V, u8)>,
    ) -> (&'shelf mut Vec<(V, u8)>, &'shelf mut u8) {
        (&mut shelf.0, &mut shelf.1)
    }

    fn filled<'shelf>(
        &self,
        shelf: &'shelf mut Shelf<(V, u8)>,
    ) -> Option<&'shelf mut Vec<(V, u8)>> {
        if shelf.0.is_empty() {
            None
        } else {
            Some(&mut shelf.0)
        }
    }

    fn own(&mut self) -> &mut Vec<(V, u8)> {
        &mut self.1
    }

    fn counted(&self) -> String {
        format!("{} {:?}", self.1.len(), self.1)
    }
}

struct Stocking;

impl Stocker for Stocking {
    type Held<V>
        = Stock<V>
    where
        V: Debug + Clone + Default;

    fn hold<V: Debug + Clone + Default>(&self, value: V) -> Stock<V> {
        Stock(value, Vec::new())
    }
}

fn lent<S: Stocker>(stocker: &S) -> String {
    let held = stocker.hold("crate");
    let mut shelf = Shelf(vec![held.part(1)], 4, VecDeque::new());
    let items = held.items(&mut shelf);
    items.push(held.part(2));
    items[0] = held.part(3);
    let pushed = format!("{shelf:?}");
    held.items(&mut shelf).clear();
    let cleared = format!("{shelf:?}");
    let caught = catch_unwind(AssertUnwindSafe(|| {
        let items = held.items(&mut shelf);
        items.push(held.part(5));
        items.push(held.part(6));
        assert!(items.len() > 5, "stocked {} parts", items.len());
    }));
    let unwound = format!("{} {shelf:?}", caught.is_err());
    let queue = held.queue(&mut shelf);
    queue.push_back(held.part(7));
    queue.push_front(held.part(8));
    queue.swap(0, 1);
    let queued = format!("{shelf:?}");
    format!("{pushed} | {cleared} | {unwound} | {queued}")
}

fn whole<S: Stocker>(stocker: &S) -> String {
    let held = stocker.hold('w');
    let mut shelf = Shelf(Vec::new(), 1, VecDeque::new());
    let lent = held.shelf(&mut shelf);
    lent.0.push(held.part(2));
    lent.1 = 9;
    lent.2.push_back(held.part(3));
    lent.0.push(held.part(4));
    let changed = format!("{shelf:?}");
    *held.shelf(&mut shelf) = Shelf(vec![held.part(5)], 6, VecDeque::new());
    let assigned = format!("{shelf:?}");
    let (items, mark) = held.split(&mut shelf);
    items.push(held.part(7));
    *mark += 1;
    if let Some(items) = held.filled(&mut shelf) {
        items.swap(0, 1);
        items.insert(1, held.part(8));
    }
    held.items(&mut shelf).truncate(2);
    let nested = format!("{shelf:?}");
    format!("{changed} | {assigned} | {nested}")
}

fn owned<S: Stocker>(stocker: &S) -> String {
    let mut held = stocker.hold(3_u16);
    let first = held.part(1);
    held.own().push(first);
    let second = held.part(2);
    let own = held.own();
    own.push(second.clone());
    own.push(second);
    own.remove(0);
    let caught = catch_unwind(AssertUnwindSafe(|| {
        let third = held.part(3);
        let own = held.own();
        own.push(third);
        own.swap(0, 2);
        assert!(own.is_empty(), "owned {} parts", own.len());
    }));
    format!("{} {}", caught.is_err(), held.counted())
}

pub(super) fn returned_places() {
    println!("{}", lent(&Stocking));
    println!("{}", whole(&Stocking));
    println!("{}", owned(&Stocking));
}
