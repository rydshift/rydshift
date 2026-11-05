//@ backend: typescript
// The TypeScript back end is handed each layout whole: it knows no type built from an impl's
// parameters and a trait method's own both, and a function that calls itself at ever larger
// types needs ever more. The Swift back end composes both of their parts' layouts.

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

pub fn grow<T: Ord>(values: Vec<T>, depth: u32) -> usize {
    //~^ ERROR rydshift: the layouts this item hands on grow without end, as those of a function that calls itself at ever larger types do
    let mut pairs: Vec<(T, u32)> = values.into_iter().zip(0..).collect();
    pairs.sort();
    if depth == 0 {
        return pairs.len();
    }
    grow(pairs, depth - 1)
}
