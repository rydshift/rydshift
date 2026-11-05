// How Rust sorts depends on the layout of what it sorts. Generic code is handed the layouts it
// needs by whoever calls it, or builds the record of its impl; drop glue hands a destructor none.

pub struct Sorted<T: Ord>(pub Vec<T>);

impl<T: Ord> Drop for Sorted<T> {
    fn drop(&mut self) {
        //~^ ERROR rydshift: a destructor that sorts values of types built from its type's parameters is not generated: drop glue hands it no layouts
        self.0.sort();
    }
}
