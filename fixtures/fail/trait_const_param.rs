//~ ERROR rydshift: const parameters on traits are not supported
pub trait Sized2<const N: usize> {
    fn size(&self) -> usize {
        N
    }
}
