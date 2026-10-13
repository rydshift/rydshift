pub trait Sized2<const N: usize> {
    //~^ ERROR rydshift: const parameters on traits are not supported
    fn size(&self) -> usize {
        N
    }
}
