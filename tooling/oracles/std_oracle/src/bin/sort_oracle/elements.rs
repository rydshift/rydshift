//! Element types of the sizes, and with and without `Copy` and interior mutability, that
//! choose between Rust's sort algorithms. Each holds a key it is compared by and the id it was
//! made with, and compares through `comparisons::compare`.

use std::cell::Cell;
use std::cmp::Ordering;

use crate::comparisons::compare;

pub trait Element: Sized {
    /// Its name, and whether it is `Copy` and `Freeze`, which a sort cannot be asked.
    const NAME: &'static str;
    const COPY: bool;
    const FREEZE: bool;
    fn new(key: u32, id: u32) -> Self;
    fn key(&self) -> u32;
    fn id(&self) -> u32;
}

macro_rules! keyed {
    ($name:ident, $copy:literal, [$($derived:ident),*], $padding:literal) => {
        #[derive($($derived),*)]
        pub struct $name {
            key: u32,
            id: u32,
            _padding: [u32; $padding],
        }

        impl Element for $name {
            const NAME: &'static str = stringify!($name);
            const COPY: bool = $copy;
            const FREEZE: bool = true;
            fn new(key: u32, id: u32) -> Self {
                Self { key, id, _padding: [0; $padding] }
            }
            fn key(&self) -> u32 {
                self.key
            }
            fn id(&self) -> u32 {
                self.id
            }
        }

        compared!($name);
    };
}

macro_rules! compared {
    ($name:ident) => {
        impl PartialEq for $name {
            fn eq(&self, other: &Self) -> bool {
                self.id() == other.id()
            }
        }

        impl Eq for $name {}

        impl PartialOrd for $name {
            fn partial_cmp(&self, other: &Self) -> Option<Ordering> {
                Some(self.cmp(other))
            }
        }

        impl Ord for $name {
            fn cmp(&self, other: &Self) -> Ordering {
                compare((self.key(), self.id()), (other.key(), other.id()))
            }
        }
    };
}

#[derive(Clone, Copy)]
pub struct Small {
    key: u16,
    id: u16,
}

impl Element for Small {
    const NAME: &'static str = "Small";
    const COPY: bool = true;
    const FREEZE: bool = true;
    // The cases keep its keys and ids below 2^16.
    fn new(key: u32, id: u32) -> Self {
        Self {
            key: key as u16,
            id: id as u16,
        }
    }
    fn key(&self) -> u32 {
        u32::from(self.key)
    }
    fn id(&self) -> u32 {
        u32::from(self.id)
    }
}

compared!(Small);

/// Interior mutability, which makes a type not `Freeze`.
pub struct Cells<const PADDING: usize> {
    key: Cell<u32>,
    id: u32,
    _padding: [u32; PADDING],
}

impl<const PADDING: usize> Element for Cells<PADDING> {
    const NAME: &'static str = if PADDING == 0 { "Cells8" } else { "Cells104" };
    const COPY: bool = false;
    const FREEZE: bool = false;
    fn new(key: u32, id: u32) -> Self {
        Self {
            key: Cell::new(key),
            id,
            _padding: [0; PADDING],
        }
    }
    fn key(&self) -> u32 {
        self.key.get()
    }
    fn id(&self) -> u32 {
        self.id
    }
}

impl<const PADDING: usize> PartialEq for Cells<PADDING> {
    fn eq(&self, other: &Self) -> bool {
        self.id() == other.id()
    }
}

impl<const PADDING: usize> Eq for Cells<PADDING> {}

impl<const PADDING: usize> PartialOrd for Cells<PADDING> {
    fn partial_cmp(&self, other: &Self) -> Option<Ordering> {
        Some(self.cmp(other))
    }
}

impl<const PADDING: usize> Ord for Cells<PADDING> {
    fn cmp(&self, other: &Self) -> Ordering {
        compare((self.key(), self.id()), (other.key(), other.id()))
    }
}

keyed!(Copy8, true, [Clone, Copy], 0);
keyed!(Copy12, true, [Clone, Copy], 1);
keyed!(Copy16, true, [Clone, Copy], 2);
keyed!(Copy24, true, [Clone, Copy], 4);
keyed!(Copy84, true, [Clone, Copy], 19);
keyed!(Copy88, true, [Clone, Copy], 20);
keyed!(Copy96, true, [Clone, Copy], 22);
keyed!(Copy104, true, [Clone, Copy], 24);
keyed!(Owned8, false, [Clone], 0);
keyed!(Owned16, false, [Clone], 2);
keyed!(Owned88, false, [Clone], 20);
keyed!(Owned104, false, [Clone], 24);
