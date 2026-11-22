//! Places of an associated type generic over a parameter of its own changed in place through a
//! `&mut` that crosses a forwarded requirement as another type: a struct of the crate's holding a
//! vector the impl pushes to, clears and swaps two elements of, one it changes and then panics,
//! the change kept as the panic unwinds, and a trait object whose trait's methods have bounds of
//! their own, at a vector of the associated type, handed places it clones into and swaps.

use std::fmt::Debug;
use std::panic::{AssertUnwindSafe, catch_unwind};

#[derive(Debug, Clone, Default)]
struct Bag<P>(Vec<P>, u8);

trait Refiller<P> {
    fn refill(&self, target: &mut P, source: &P)
    where
        P: Clone;

    fn swapped(&self, left: &mut P, right: &mut P);
}

struct Plain;

impl<P: Debug> Refiller<P> for Plain {
    fn refill(&self, target: &mut P, source: &P)
    where
        P: Clone,
    {
        println!("plain refills {target:?} from {source:?}");
        target.clone_from(source);
    }

    fn swapped(&self, left: &mut P, right: &mut P) {
        std::mem::swap(left, right);
    }
}

trait Mutated: Debug {
    type Part: Debug + Clone;

    fn part(&self) -> Self::Part;

    fn fill(&self, bag: &mut Bag<Self::Part>, panics: bool);

    fn emptied(&self, bag: &mut Bag<Self::Part>);

    fn refilled(&self, refiller: &dyn Refiller<Vec<Self::Part>>) -> String;

    fn refiller(&self) -> Box<dyn Refiller<Vec<Self::Part>>>;
}

trait Mutator {
    type Held<V>: Mutated
    where
        V: Debug + Clone + Default;

    fn hold<V: Debug + Clone + Default>(&self, value: V) -> Self::Held<V>;
}

#[derive(Debug)]
struct Holder<V>(V, u8);

impl<V: Debug + Clone + Default> Mutated for Holder<V> {
    type Part = (V, u8);

    fn part(&self) -> (V, u8) {
        (self.0.clone(), self.1)
    }

    fn fill(&self, bag: &mut Bag<(V, u8)>, panics: bool) {
        bag.0.push(self.part());
        bag.0.push((V::default(), bag.1));
        bag.0.swap(0, 1);
        bag.1 = bag.1.wrapping_add(1);
        assert!(!panics, "filled {} parts", bag.0.len());
    }

    fn emptied(&self, bag: &mut Bag<(V, u8)>) {
        bag.0.clear();
        bag.1 = 0;
    }

    fn refilled(&self, refiller: &dyn Refiller<Vec<(V, u8)>>) -> String {
        let mut target = vec![(V::default(), 0)];
        refiller.refill(&mut target, &vec![self.part(), self.part()]);
        let mut other = Vec::new();
        refiller.swapped(&mut target, &mut other);
        format!("{target:?} {other:?}")
    }

    fn refiller(&self) -> Box<dyn Refiller<Vec<(V, u8)>>> {
        Box::new(Plain)
    }
}

struct Holding(u8);

impl Mutator for Holding {
    type Held<V>
        = Holder<V>
    where
        V: Debug + Clone + Default;

    fn hold<V: Debug + Clone + Default>(&self, value: V) -> Holder<V> {
        Holder(value, self.0)
    }
}

fn mutated<M: Mutator>(mutator: &M) -> String {
    let held = mutator.hold("tile");
    let mut bag = Bag(Vec::new(), 3);
    held.fill(&mut bag, false);
    let filled = format!("{bag:?}");
    let caught = catch_unwind(AssertUnwindSafe(|| held.fill(&mut bag, true)));
    let unwound = format!("{} {bag:?}", caught.is_err());
    held.emptied(&mut bag);
    let refilled = held.refilled(&Plain);
    let refiller = held.refiller();
    let mut target = vec![held.part()];
    let mut source = vec![held.part(), held.part(), held.part()];
    refiller.refill(&mut target, &source);
    refiller.swapped(&mut target, &mut source);
    format!(
        "{filled} | {unwound} | {bag:?} | {refilled} | {} {}",
        target.len(),
        source.len()
    )
}

pub(super) fn mutated_places() {
    println!("{}", mutated(&Holding(5)));
}
