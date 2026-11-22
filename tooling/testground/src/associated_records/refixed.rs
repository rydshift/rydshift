//! Values of an associated type generic over a parameter of its own used in generic code through
//! a bound by a trait of the crate's whose methods take and give trait objects of the crate's at
//! a vector of the associated type, whose trait's methods have bounds of their own that fix a
//! witness at a struct of the crate's holding the trait's parameter, and a bound by a trait of the
//! crate's whose own method has a bound of its own on `Self`, called by the impl on objects generic
//! code makes and by generic code on objects the impl makes.

use std::fmt::Debug;

#[derive(Debug, Clone, PartialEq)]
struct Wrapped<P>(P, u8);

trait Counted {
    fn counted(&self) -> String;

    fn doubled(&self) -> (Self, Self)
    where
        Self: Clone + Sized;
}

impl<V: Debug> Counted for Vec<V> {
    fn counted(&self) -> String {
        format!("{} counted, last {:?}", self.len(), self.last())
    }

    fn doubled(&self) -> (Self, Self)
    where
        Self: Clone,
    {
        println!("doubled {self:?}");
        (self.clone(), self.clone())
    }
}

trait Keeper<P> {
    fn wrapped(&self, part: Wrapped<P>) -> String
    where
        Wrapped<P>: Clone + Debug + PartialEq;

    fn twice(&self, part: &P) -> String
    where
        P: Counted + Clone;
}

struct Plain;

impl<P> Keeper<P> for Plain {
    fn wrapped(&self, part: Wrapped<P>) -> String
    where
        Wrapped<P>: Clone + Debug + PartialEq,
    {
        let copy = part.clone();
        format!("plain {copy:?} {}", copy == part)
    }

    fn twice(&self, part: &P) -> String
    where
        P: Counted + Clone,
    {
        let (left, right) = part.doubled();
        format!("plain {} / {}", left.counted(), right.counted())
    }
}

trait Refixed: Debug {
    type Part: Debug + Clone + PartialEq;

    fn part(&self) -> Self::Part;

    fn kept(&self, keeper: &dyn Keeper<Vec<Self::Part>>) -> String;

    fn keeper(&self) -> Box<dyn Keeper<Vec<Self::Part>>>;
}

trait Refixer {
    type Held<V>: Refixed
    where
        V: Debug + Clone + PartialEq;

    fn hold<V: Debug + Clone + PartialEq>(&self, value: V) -> Self::Held<V>;
}

#[derive(Debug)]
struct Holder<V>(V, u8);

impl<V: Debug + Clone + PartialEq> Refixed for Holder<V> {
    type Part = (V, u8);

    fn part(&self) -> (V, u8) {
        (self.0.clone(), self.1)
    }

    fn kept(&self, keeper: &dyn Keeper<Vec<(V, u8)>>) -> String {
        format!(
            "[{} | {}]",
            keeper.wrapped(Wrapped(vec![self.part()], self.1)),
            keeper.twice(&vec![self.part(), self.part()])
        )
    }

    fn keeper(&self) -> Box<dyn Keeper<Vec<(V, u8)>>> {
        Box::new(Plain)
    }
}

struct Holding(u8);

impl Refixer for Holding {
    type Held<V>
        = Holder<V>
    where
        V: Debug + Clone + PartialEq;

    fn hold<V: Debug + Clone + PartialEq>(&self, value: V) -> Holder<V> {
        Holder(value, self.0)
    }
}

fn refixed<R: Refixer>(refixer: &R) -> String {
    let held = refixer.hold("tile");
    let kept = held.kept(&Plain);
    let keeper = held.keeper();
    format!(
        "{kept} | {} | {}",
        keeper.wrapped(Wrapped(vec![held.part()], 8)),
        keeper.twice(&vec![held.part()])
    )
}

pub(super) fn refixed_objects() {
    println!("{}", refixed(&Holding(4)));
}
