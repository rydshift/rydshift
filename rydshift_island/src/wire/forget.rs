//! What the island lets go of without a destructor of the program's running: the copy it reads
//! of a value the program lends it for a call, which is the program's to drop. The copy's memory
//! is freed, and what each of its parts holds is let go of the same way, so a struct or an enum
//! of the program's at any depth never runs its `Drop`.

use crate::__rydshift_extern_std::collections::{BTreeMap, BTreeSet};
use crate::__rydshift_extern_std::ops::Range;
use crate::__rydshift_extern_std::{boxed::Box, string::String, vec::Vec};

/// A copy of a value the program lent, let go of without the program's destructors.
pub trait Forget {
    fn forget(self);
}

/// What runs no code of the program's as it drops is dropped as the function ends.
macro_rules! forgotten_as_dropped {
    ($($value:ty),*) => {$(
        impl Forget for $value {
            fn forget(self) {}
        }
    )*};
}

forgotten_as_dropped!(
    bool,
    char,
    (),
    std::cmp::Ordering,
    std::process::ExitCode,
    std::time::Duration,
    std::net::IpAddr,
    std::net::Ipv4Addr,
    std::net::Ipv6Addr,
    std::net::SocketAddr,
    std::net::SocketAddrV4,
    std::net::SocketAddrV6,
    i8,
    i16,
    i32,
    i64,
    i128,
    isize,
    u8,
    u16,
    u32,
    u64,
    u128,
    usize,
    f32,
    f64,
    String,
    Box<str>,
    std::io::ErrorKind,
    std::fmt::Error,
    std::string::FromUtf8Error,
    super::format::Spec,
    super::handle::Address,
    super::handle::Elements,
    super::lend::LentString
);

/// A reference owns nothing, so nothing of the program's drops with it: text kept for the run
/// stays kept, and what a lent value borrows is let go of by what holds it.
impl<Referred: ?Sized> Forget for &Referred {
    fn forget(self) {}
}

/// A marker holds no value of the type it names, so nothing of the program's drops with it.
impl<Marked: ?Sized> Forget for std::marker::PhantomData<Marked> {
    fn forget(self) {}
}

#[cfg(any(unix, target_os = "wasi"))]
forgotten_as_dropped!(
    std::ffi::OsString,
    std::path::PathBuf,
    super::paths::LentOsString
);

impl<Value: Forget> Forget for Box<Value> {
    fn forget(self) {
        (*self).forget();
    }
}

impl<Element: Forget> Forget for Box<[Element]> {
    fn forget(self) {
        self.into_vec().forget();
    }
}

impl<Element: Forget> Forget for Vec<Element> {
    fn forget(self) {
        self.into_iter().for_each(Forget::forget);
    }
}

impl<Element: Forget, const LENGTH: usize> Forget for [Element; LENGTH] {
    fn forget(self) {
        // By value in every edition, as the method is from 2021's on alone.
        IntoIterator::into_iter(self).for_each(Forget::forget);
    }
}

impl<Value: Forget> Forget for Option<Value> {
    fn forget(self) {
        if let Some(value) = self {
            value.forget();
        }
    }
}

impl<Value: Forget, Failure: Forget> Forget for Result<Value, Failure> {
    fn forget(self) {
        match self {
            Ok(value) => value.forget(),
            Err(failure) => failure.forget(),
        }
    }
}

impl<Broken: Forget, Continued: Forget> Forget for std::ops::ControlFlow<Broken, Continued> {
    fn forget(self) {
        match self {
            std::ops::ControlFlow::Continue(value) => value.forget(),
            std::ops::ControlFlow::Break(value) => value.forget(),
        }
    }
}

impl<Index: Forget> Forget for Range<Index> {
    fn forget(self) {
        self.start.forget();
        self.end.forget();
    }
}

impl<Key: Forget, Value: Forget> Forget for BTreeMap<Key, Value> {
    fn forget(self) {
        self.into_iter().for_each(|(key, value)| {
            key.forget();
            value.forget();
        });
    }
}

impl<Element: Forget> Forget for BTreeSet<Element> {
    fn forget(self) {
        self.into_iter().for_each(Forget::forget);
    }
}

macro_rules! tuples {
    ($(($($field:ident $name:ident),+))*) => {$(
        impl<$($field: Forget),+> Forget for ($($field,)+) {
            fn forget(self) {
                let ($($name,)+) = self;
                $($name.forget();)+
            }
        }
    )*};
}

tuples! {
    (First first)
    (First first, Second second)
    (First first, Second second, Third third)
    (First first, Second second, Third third, Fourth fourth)
    (First first, Second second, Third third, Fourth fourth, Fifth fifth)
    (First first, Second second, Third third, Fourth fourth, Fifth fifth, Sixth sixth)
    (First first, Second second, Third third, Fourth fourth, Fifth fifth, Sixth sixth, Seventh seventh)
    (First first, Second second, Third third, Fourth fourth, Fifth fifth, Sixth sixth, Seventh seventh, Eighth eighth)
}

/// The copy an export holds of what it lends for the call alone, let go of without the
/// program's destructors once the call is over.
pub struct Copied<Value: Forget>(Option<Value>);

impl<Value: Forget> Copied<Value> {
    pub fn new(value: Value) -> Self {
        Copied(Some(value))
    }

    /// The copy, which is there until it is let go of.
    pub fn get(&self) -> Option<&Value> {
        self.0.as_ref()
    }
}

/// A copy inside another lets go of what it holds as it drops.
impl<Value: Forget> Forget for Copied<Value> {
    fn forget(self) {}
}

impl<Value: Forget> Drop for Copied<Value> {
    fn drop(&mut self) {
        if let Some(value) = self.0.take() {
            value.forget();
        }
    }
}
