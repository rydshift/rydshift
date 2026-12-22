// The item a copying iterator lends its adapters is a value of the standard library's own while it
// steps, in no place of the program's: there is no address to read.

pub fn addresses(ends: &[u32]) -> usize {
    ends.iter()
        .copied()
        .filter(|end| std::ptr::from_ref(end).addr() != 0)
        //~^ ERROR rydshift: a raw pointer, or a trait object, made of a place
        .count()
}
