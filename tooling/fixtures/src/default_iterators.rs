//! Empty defaults of mutable views and standard iterator states.

pub fn main() {
    let slice: &mut [i32] = Default::default();
    let text: &mut str = Default::default();
    let mut iter: std::slice::Iter<'static, i32> = Default::default();
    let mut iter_mut: std::slice::IterMut<'static, i32> = Default::default();
    let mut into_iter: std::vec::IntoIter<i32> = Default::default();
    let mut empty: std::iter::Empty<i32> = Default::default();
    println!("views {} {}", slice.len(), text.len());
    println!(
        "iterators {:?} {:?} {:?} {:?}",
        iter.next(),
        iter_mut.next(),
        into_iter.next(),
        empty.next()
    );
}
