// How Rust sorts depends on the layout of what it sorts. Generic code is handed the layouts it
// needs by whoever calls it, or builds the record of its impl; a call through a trait cannot
// hand a method the layout of a type built from the method's own parameters, drop glue hands a
// destructor none, and a function that calls itself at ever larger types needs ever more.

pub trait Arrange {
    fn arrange_with<U: Ord>(&mut self, extra: &mut [U]);
}

impl Arrange for u32 {
    fn arrange_with<U: Ord>(&mut self, extra: &mut [U]) {
        //~^ ERROR rydshift: this method sorts values of `U`, built from its own type parameters, whose layout a call through its trait cannot hand it
        extra.sort();
    }
}

pub struct Sorted<T: Ord>(pub Vec<T>);

impl<T: Ord> Drop for Sorted<T> {
    fn drop(&mut self) {
        //~^ ERROR rydshift: a destructor that sorts values of types built from its type's parameters is not generated: drop glue hands it no layouts
        self.0.sort();
    }
}

pub fn grow<T: Ord>(values: Vec<T>, depth: u32) -> usize {
    //~^ ERROR rydshift: the layouts this item hands on grow without end, as those of a function that calls itself at ever larger types do
    let mut pairs: Vec<(T, u32)> = values.into_iter().zip(0..).collect();
    pairs.sort();
    if depth == 0 {
        return pairs.len();
    }
    grow(pairs, depth - 1)
}
