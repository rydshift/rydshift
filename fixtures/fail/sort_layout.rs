// How Rust sorts depends on the layout of what it sorts. Generic code is handed the layouts it
// needs by whoever calls it, or builds the record of its impl, and a trait's method those its own
// parameters build by each call through the trait; neither knows a type built from an impl's
// parameters and the method's own both, drop glue hands a destructor none, and a function that
// calls itself at ever larger types needs ever more.

pub trait Arrange {
    fn arrange_with<U: Ord + Copy>(&mut self, extra: &[U]);
}

impl<T: Ord + Copy> Arrange for Vec<T> {
    fn arrange_with<U: Ord + Copy>(&mut self, extra: &[U]) {
        //~^ ERROR rydshift: this method sorts values of `(T, U)`, built from its impl's type parameters and its own both, whose layout neither its impl's record nor a call through its trait knows whole
        let mut pairs: Vec<(T, U)> = self.iter().copied().zip(extra.iter().copied()).collect();
        pairs.sort();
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
