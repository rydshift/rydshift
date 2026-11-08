//@ backend: swift
// What the Swift back end does not translate is an error at it.
pub struct Row<const N: usize>;

impl<const N: usize> Drop for Row<N> {
    fn drop(&mut self) {
        let _ = N; //~ ERROR rydshift: the Swift back end does not translate a const parameter nothing hands the code that reads it, such as a destructor's
    }
}
