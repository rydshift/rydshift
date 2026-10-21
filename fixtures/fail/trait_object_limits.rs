// What a trait object cannot be: a standard trait's that the runtime has no vtable for.

pub fn iterate() -> Option<u8> {
    let mut items: Box<dyn Iterator<Item = u8>> = Box::new(vec![1u8].into_iter());
    //~^ ERROR rydshift: standard trait object `dyn Iterator` is not supported
    items.next()
}
