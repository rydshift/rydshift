//! Values of an associated type generic over a parameter of its own used in generic code through
//! a bound by a trait of the crate's whose methods take and give trait objects of the crate's at
//! a vector of the associated type and at an iterator of the crate's holding one, whose trait's
//! methods are bound by `IntoIterator`, `FromIterator`, `Extend`, `Sum`, `Product` and `Iterator`
//! on its parameter, at a type Swift's cast makes no value of one of the other side's: called by
//! the impl on objects generic code makes and by generic code on objects the impl makes, the
//! iterator's own `count`, `last` and `nth` called through the bound.

use std::fmt::Debug;
use std::iter::{Product, Sum};

/// How many items were summed or multiplied, of any type.
struct Tally(usize, &'static str);

impl<T> Sum<T> for Tally {
    fn sum<I: Iterator<Item = T>>(items: I) -> Self {
        Tally(items.count(), "summed")
    }
}

impl<T> Product<T> for Tally {
    fn product<I: Iterator<Item = T>>(items: I) -> Self {
        Tally(items.count(), "multiplied")
    }
}

/// The items of a vector, given back to front, whose impl of `Iterator` writes its own `count`,
/// `last` and `nth`.
#[derive(Debug, Clone)]
struct Drip<T>(Vec<T>);

impl<T: Debug> Iterator for Drip<T> {
    type Item = T;

    fn next(&mut self) -> Option<T> {
        self.0.pop()
    }

    fn count(self) -> usize {
        println!("drip counts {:?}", self.0);
        self.0.len()
    }

    fn last(mut self) -> Option<T> {
        println!("drip's last of {}", self.0.len());
        if self.0.is_empty() {
            None
        } else {
            Some(self.0.remove(0))
        }
    }

    fn nth(&mut self, index: usize) -> Option<T> {
        println!("drip's nth {index}");
        for _ in 0..index {
            self.0.pop()?;
        }
        self.0.pop()
    }
}

trait Walker<P> {
    fn walked(&self, part: P) -> String
    where
        P: IntoIterator + Debug;

    fn gathered(&self, part: P) -> P
    where
        P: IntoIterator + FromIterator<<P as IntoIterator>::Item>;

    fn extended(&self, part: &mut P, more: P)
    where
        P: IntoIterator + Extend<<P as IntoIterator>::Item>;

    fn tallied(&self, part: P) -> String
    where
        P: IntoIterator + Clone,
        Tally: Sum<<P as IntoIterator>::Item> + Product<<P as IntoIterator>::Item>;
}

trait Stepper<P> {
    fn stepped(&self, part: P) -> String
    where
        P: Iterator + Clone + Debug,
        <P as Iterator>::Item: Debug;
}

struct Plain;

impl<P> Walker<P> for Plain {
    fn walked(&self, part: P) -> String
    where
        P: IntoIterator + Debug,
    {
        let shown = format!("{part:?}");
        format!("plain walks {shown}: {}", part.into_iter().count())
    }

    fn gathered(&self, part: P) -> P
    where
        P: IntoIterator + FromIterator<<P as IntoIterator>::Item>,
    {
        part.into_iter().skip(1).collect()
    }

    fn extended(&self, part: &mut P, more: P)
    where
        P: IntoIterator + Extend<<P as IntoIterator>::Item>,
    {
        part.extend(more);
    }

    fn tallied(&self, part: P) -> String
    where
        P: IntoIterator + Clone,
        Tally: Sum<<P as IntoIterator>::Item> + Product<<P as IntoIterator>::Item>,
    {
        let summed: Tally = part.clone().into_iter().sum();
        let multiplied: Tally = part.into_iter().product();
        format!(
            "{} {} {} {}",
            summed.1, summed.0, multiplied.1, multiplied.0
        )
    }
}

impl<P> Stepper<P> for Plain {
    fn stepped(&self, part: P) -> String
    where
        P: Iterator + Clone + Debug,
        <P as Iterator>::Item: Debug,
    {
        let shown = format!("{part:?}");
        let mut stepping = part.clone();
        let second = stepping.nth(1);
        let counted = part.clone().count();
        format!(
            "plain steps {shown}: {counted} {:?} {second:?} {:?}",
            part.last(),
            stepping.next()
        )
    }
}

trait Walked: Debug {
    type Part: Debug + Clone;

    fn part(&self, mark: u8) -> Self::Part;

    fn walk(&self, walker: &dyn Walker<Vec<Self::Part>>) -> String;

    fn step(&self, stepper: &dyn Stepper<Drip<Self::Part>>) -> String;

    fn walker(&self) -> Box<dyn Walker<Vec<Self::Part>>>;

    fn stepper(&self) -> Box<dyn Stepper<Drip<Self::Part>>>;
}

trait Walking {
    type Held<V>: Walked
    where
        V: Debug + Clone;

    fn hold<V: Debug + Clone>(&self, value: V) -> Self::Held<V>;
}

#[derive(Debug)]
struct Holder<V>(V);

impl<V: Debug + Clone> Walked for Holder<V> {
    type Part = (V, u8);

    fn part(&self, mark: u8) -> (V, u8) {
        (self.0.clone(), mark)
    }

    fn walk(&self, walker: &dyn Walker<Vec<(V, u8)>>) -> String {
        let mut parts = walker.gathered(vec![self.part(1), self.part(2), self.part(3)]);
        walker.extended(&mut parts, vec![self.part(4)]);
        format!(
            "[{} | {}]",
            walker.walked(parts.clone()),
            walker.tallied(parts)
        )
    }

    fn step(&self, stepper: &dyn Stepper<Drip<(V, u8)>>) -> String {
        stepper.stepped(Drip(vec![self.part(5), self.part(6), self.part(7)]))
    }

    fn walker(&self) -> Box<dyn Walker<Vec<(V, u8)>>> {
        Box::new(Plain)
    }

    fn stepper(&self) -> Box<dyn Stepper<Drip<(V, u8)>>> {
        Box::new(Plain)
    }
}

struct Holding;

impl Walking for Holding {
    type Held<V>
        = Holder<V>
    where
        V: Debug + Clone;

    fn hold<V: Debug + Clone>(&self, value: V) -> Holder<V> {
        Holder(value)
    }
}

fn walked<W: Walking>(walking: &W) -> String {
    let held = walking.hold("bead");
    let walk = held.walk(&Plain);
    let step = held.step(&Plain);
    let walker = held.walker();
    let mut parts = walker.gathered(vec![held.part(8), held.part(9)]);
    walker.extended(&mut parts, vec![held.part(10), held.part(11)]);
    let stepper = held.stepper();
    format!(
        "{walk} | {step} | {} | {} | {}",
        walker.walked(parts.clone()),
        walker.tallied(parts),
        stepper.stepped(Drip(vec![held.part(12), held.part(13)]))
    )
}

pub(super) fn walked_bounds() {
    println!("{}", walked(&Holding));
}
