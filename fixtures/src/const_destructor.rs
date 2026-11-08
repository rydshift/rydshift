//! Const arguments carried by values into drop glue: distinct instantiations hand their
//! destructor distinct values, including one forwarded through a generic function.

pub struct Buffer<const N: usize> {
    label: &'static str,
}

impl<const N: usize> Drop for Buffer<N> {
    fn drop(&mut self) {
        println!("drop {} of {}", self.label, N);
    }
}

fn make<const N: usize>(label: &'static str) -> Buffer<N> {
    Buffer { label }
}

pub fn main() {
    let small = make::<3>("small");
    let large = make::<64>("large");
    drop(small);
    drop(large);
}
