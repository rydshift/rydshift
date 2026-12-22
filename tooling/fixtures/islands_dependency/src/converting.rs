//! A field whose conversions only an island runs, behind a trait of a module the crate keeps for
//! what its macros write: generic over what the field holds, as a derive's helpers are. A crate
//! that re-exports the module whole gives its dependents the trait and its functions.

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
}
