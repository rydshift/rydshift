//@ backend: swift
// What the Swift back end does not translate is an error at it.
pub trait Width {
    fn width(&self) -> usize;
}

pub struct Row<const N: usize>;

impl<const N: usize> Width for Row<N> {
    fn width(&self) -> usize {
        N //~ ERROR rydshift: the Swift back end does not translate a const parameter outside a function of a module or of a type's own impl, which alone are handed one
    }
}

pub struct Noisy;

impl Drop for Noisy {
    fn drop(&mut self) {}
}

pub fn handed(pinned: std::pin::Pin<&mut Noisy>) {
    let _ = pinned;
}

pub fn pinned_argument() {
    handed(std::pin::pin!(Noisy)); //~ ERROR rydshift: the Swift back end does not translate a `super let` of a value with a destructor that a temporary's scope drops
}

pub fn cycled_closure(suffix: String) -> Vec<usize> {
    ["a"].iter().map(move |word| word.len() + suffix.len()).cycle().take(2).collect() //~ ERROR rydshift: the Swift back end does not translate a clone of a closure that holds values a clone copies
}

#[derive(Clone)]
pub struct Countdown(u8);

impl Iterator for Countdown {
    type Item = u8;

    fn next(&mut self) -> Option<u8> {
        self.0 = self.0.checked_sub(1)?;
        Some(self.0)
    }
}

pub fn cycled_countdown() -> Vec<u8> {
    Countdown(2).cycle().take(3).collect() //~ ERROR rydshift: the Swift back end does not translate a clone of an iterator of the crate's, or of one a bound hands in, that the standard library holds
}
