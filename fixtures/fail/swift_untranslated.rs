//@ backend: swift
// What the Swift back end does not translate is an error at it.
pub struct Row<const N: usize>;

impl<const N: usize> Drop for Row<N> {
    fn drop(&mut self) {
        let _ = N; //~ ERROR rydshift: the Swift back end does not translate a const parameter nothing hands the code that reads it, such as a destructor's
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
