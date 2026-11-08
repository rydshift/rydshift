// A trait object of a standard trait for which the runtime has no vtable.

pub fn viewed() -> usize {
    let text: Box<dyn AsRef<str>> = Box::new(String::from("text"));
    //~^ ERROR rydshift: standard trait object `dyn AsRef` is not supported
    text.as_ref().as_ref().len()
}
