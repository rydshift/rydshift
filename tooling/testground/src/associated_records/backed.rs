//! Values of an associated type generic over a parameter of its own used in generic code through
//! a bound by a trait of the crate's whose methods take and give trait objects of the crate's at
//! an iterator of the crate's holding the associated type, whose trait's methods are bound by
//! `DoubleEndedIterator`, its items fixed at the associated type, and by `ExactSizeIterator`, at a
//! type Swift's cast makes no value of one of the other side's: called by the impl on objects
//! generic code makes and by generic code on objects the impl makes, the iterator's own
//! `nth_back` and `len` called through the bounds.

use std::fmt::Debug;

/// The items of a vector, given front to back, whose impls write their own `nth_back` and `len`.
#[derive(Debug, Clone)]
struct Drip<T>(Vec<T>);

impl<T: Debug> Iterator for Drip<T> {
    type Item = T;

    fn next(&mut self) -> Option<T> {
        if self.0.is_empty() {
            None
        } else {
            Some(self.0.remove(0))
        }
    }

    fn size_hint(&self) -> (usize, Option<usize>) {
        (self.0.len(), Some(self.0.len()))
    }
}

impl<T: Debug> DoubleEndedIterator for Drip<T> {
    fn next_back(&mut self) -> Option<T> {
        self.0.pop()
    }

    fn nth_back(&mut self, index: usize) -> Option<T> {
        println!("drip's nth_back {index} of {:?}", self.0);
        for _ in 0..index {
            self.0.pop()?;
        }
        self.0.pop()
    }
}

impl<T: Debug> ExactSizeIterator for Drip<T> {
    fn len(&self) -> usize {
        println!("drip's len of {}", self.0.len());
        self.0.len()
    }
}

trait Backer<P, T> {
    fn backed(&self, part: P) -> String
    where
        P: DoubleEndedIterator<Item = T> + Clone + Debug,
        T: Debug;

    fn measured(&self, part: P) -> String
    where
        P: ExactSizeIterator + Clone + Debug;
}

struct Plain;

impl<P, T> Backer<P, T> for Plain {
    fn backed(&self, part: P) -> String
    where
        P: DoubleEndedIterator<Item = T> + Clone + Debug,
        T: Debug,
    {
        let shown = format!("{part:?}");
        let mut stepping = part.clone();
        let back = stepping.next_back();
        let nth = stepping.nth_back(1);
        let reversed: Vec<T> = part.rev().collect();
        format!(
            "plain backs {shown}: {back:?} {nth:?} {reversed:?} {:?}",
            stepping.next()
        )
    }

    fn measured(&self, part: P) -> String
    where
        P: ExactSizeIterator + Clone + Debug,
    {
        let shown = format!("{part:?}");
        let mut stepping = part.clone();
        let first = stepping.next().is_some();
        format!(
            "plain measures {shown}: {} {first} {}",
            part.len(),
            stepping.len()
        )
    }
}

trait Backed: Debug {
    type Part: Debug + Clone;

    fn part(&self, mark: u8) -> Self::Part;

    fn back(&self, backer: &dyn Backer<Drip<Self::Part>, Self::Part>) -> String;

    fn backer(&self) -> Box<dyn Backer<Drip<Self::Part>, Self::Part>>;
}

trait Backing {
    type Held<V>: Backed
    where
        V: Debug + Clone;

    fn hold<V: Debug + Clone>(&self, value: V) -> Self::Held<V>;
}

#[derive(Debug)]
struct Holder<V>(V);

impl<V: Debug + Clone> Backed for Holder<V> {
    type Part = (V, u8);

    fn part(&self, mark: u8) -> (V, u8) {
        (self.0.clone(), mark)
    }

    fn back(&self, backer: &dyn Backer<Drip<(V, u8)>, (V, u8)>) -> String {
        format!(
            "[{} | {}]",
            backer.backed(Drip(vec![self.part(1), self.part(2), self.part(3)])),
            backer.measured(Drip(vec![self.part(4), self.part(5)]))
        )
    }

    fn backer(&self) -> Box<dyn Backer<Drip<(V, u8)>, (V, u8)>> {
        Box::new(Plain)
    }
}

struct Holding;

impl Backing for Holding {
    type Held<V>
        = Holder<V>
    where
        V: Debug + Clone;

    fn hold<V: Debug + Clone>(&self, value: V) -> Holder<V> {
        Holder(value)
    }
}

fn backed<B: Backing>(backing: &B) -> String {
    let held = backing.hold("knot");
    let back = held.back(&Plain);
    let backer = held.backer();
    format!(
        "{back} | {} | {}",
        backer.backed(Drip(vec![
            held.part(6),
            held.part(7),
            held.part(8),
            held.part(9)
        ])),
        backer.measured(Drip(vec![held.part(10)]))
    )
}

pub(super) fn backed_bounds() {
    println!("{}", backed(&Holding));
}
