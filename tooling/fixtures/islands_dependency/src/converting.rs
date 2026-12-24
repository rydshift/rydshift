//! A field whose conversions only an island runs, behind a trait of a module the crate keeps for
//! what its macros write: generic over what the field holds, as a derive's helpers are. A crate
//! that re-exports the module whole gives its dependents the trait and its functions. A field of a
//! measured value converts by an impl of `Field` itself, which a call through `&Field` finds before
//! the impl of `&Field`, and a kind is described by a closure the caller hands.

/// A value a conversion is of.
pub struct Field<T> {
    pub value: T,
}

impl<T> Field<T> {
    pub const fn new(value: T) -> Self {
        Self { value }
    }
}

#[doc(hidden)]
pub mod __private {
    use super::Field;

    /// What a field is converted as, written and read back.
    pub trait Convert<T> {
        fn kind(&self) -> u32;
        fn write(&self, value: T) -> u64;
        fn read(&self) -> T;
    }

    /// A value a field converts by its own impl.
    pub trait Measured: Copy + Into<u64> {}

    impl Measured for u64 {}

    impl<T: Measured> Convert<T> for Field<T> {
        fn kind(&self) -> u32 {
            set_aside!();
            u32::try_from(size_of::<T>()).unwrap_or(u32::MAX) * 10
        }

        fn write(&self, value: T) -> u64 {
            set_aside!();
            value.into() * self.value.into()
        }

        fn read(&self) -> T {
            set_aside!();
            self.value
        }
    }

    impl<T: Copy + Into<u64>> Convert<T> for &Field<T> {
        fn kind(&self) -> u32 {
            set_aside!();
            u32::try_from(size_of::<T>()).unwrap_or(u32::MAX)
        }

        fn write(&self, value: T) -> u64 {
            set_aside!();
            value.into() + self.value.into()
        }

        fn read(&self) -> T {
            set_aside!();
            self.value
        }
    }

    /// The kind of a field, which the crates that name it instantiate in their islands.
    pub fn kind_of<T: Copy + Into<u64>>(field: &Field<T>) -> u32 {
        set_aside!();
        field.kind()
    }

    /// The kind `describe` gives a value of `T`, which the crates that name it instantiate in
    /// their islands with the closure they hand.
    pub fn described<T>(describe: impl FnOnce() -> u32) -> u32 {
        set_aside!();
        describe() + u32::try_from(size_of::<T>()).unwrap_or(u32::MAX)
    }
}
