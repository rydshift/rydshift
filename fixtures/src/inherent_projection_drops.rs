//! A type whose fields hold projections of its parameters, and an inherent impl of it whose
//! functions drop values of them: by assignment, by a step that replaces one, and by clearing;
//! called directly and through generic code; an impl at a given type of what the projection is
//! of, and a projection of a trait of the crate's.

pub struct Noisy(pub u8);

impl Drop for Noisy {
    fn drop(&mut self) {
        println!("drop {}", self.0);
    }
}

pub struct Holder<I: Iterator> {
    pub source: I,
    pub item: Option<I::Item>,
}

impl<I: Iterator> Holder<I> {
    pub fn step(&mut self) {
        self.item = self.source.next();
    }

    pub fn clear(&mut self) {
        self.item = None;
    }

    pub fn swapped(&mut self, replacement: I::Item) -> Option<I::Item> {
        self.item.replace(replacement)
    }
}

pub struct Bare<T: IntoIterator> {
    pub iter: Option<T::IntoIter>,
}

impl<T: IntoIterator> Bare<T> {
    pub fn reset(&mut self) {
        self.iter = None;
    }
}

impl<T> Holder<std::vec::IntoIter<T>> {
    pub fn drained(&mut self) {
        self.item = None;
        self.source = Vec::new().into_iter();
    }
}

pub trait Source {
    type Out;
    fn out(&mut self) -> Option<Self::Out>;
}

pub struct Counter(pub u8);

impl Source for Counter {
    type Out = Noisy;
    fn out(&mut self) -> Option<Noisy> {
        self.0 = self.0.checked_sub(1)?;
        Some(Noisy(20 + self.0))
    }
}

pub struct Pulled<S: Source> {
    pub source: S,
    pub last: Option<S::Out>,
}

impl<S: Source> Pulled<S> {
    pub fn pull(&mut self) {
        self.last = self.source.out();
    }
}

fn cleared<I: Iterator>(holder: &mut Holder<I>) {
    holder.step();
    println!("stepped");
    holder.clear();
    println!("cleared");
}

pub fn main() {
    let mut holder = Holder {
        source: vec![Noisy(1), Noisy(2), Noisy(3)].into_iter(),
        item: None,
    };
    holder.step();
    holder.step();
    println!("before clear");
    holder.clear();
    let old = holder.swapped(Noisy(9));
    println!("swapped {}", old.is_none());
    cleared(&mut holder);
    let mut bare: Bare<Vec<Noisy>> = Bare {
        iter: Some(vec![Noisy(4), Noisy(5)].into_iter()),
    };
    bare.reset();
    let mut drained = Holder {
        source: vec![Noisy(6), Noisy(7)].into_iter(),
        item: None,
    };
    drained.step();
    drained.drained();
    println!("drained");
    let mut pulled = Pulled {
        source: Counter(3),
        last: None,
    };
    pulled.pull();
    pulled.pull();
    println!("pulled");
    println!("end");
}
