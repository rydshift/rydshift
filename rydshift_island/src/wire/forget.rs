//! What the island lets go of without a destructor of the program's running: the copy it reads
//! of a value the program lends it for a call, which is the program's to drop. The copy's memory
//! is freed, and what each of its parts holds is let go of the same way, so a struct or an enum
//! of the program's at any depth never runs its `Drop`.

use crate::__rydshift_extern_std::ops::Range;
use crate::__rydshift_extern_std::task::Poll;
use crate::__rydshift_extern_std::{boxed::Box, string::String, vec::Vec};

use super::cells::Walker;

/// A copy of a value the program lent, let go of without the program's destructors.
pub trait Forget {
    fn forget(self);

    /// Visits each part of the value that may hold a cell or a shared allocation, where it is and
    /// in the order the parts cross.
    fn walk(&self, _walker: &mut Walker) {}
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
    std::io::ErrorKind,
    std::fmt::Error,
    std::string::FromUtf8Error,
    super::format::Spec,
    super::handle::Address,
    super::handle::Elements
);

/// Text owns its bytes, which a reference may refer to.
impl Forget for String {
    fn forget(self) {}

    fn walk(&self, walker: &mut Walker) {
        walker.text(self);
    }
}

impl Forget for Box<str> {
    fn forget(self) {}

    fn walk(&self, walker: &mut Walker) {
        walker.text(self);
    }
}

/// A reference owns nothing, so nothing of the program's drops with it: text kept for the run
/// stays kept, and what a lent value borrows is let go of by what holds it.
impl<Referred: ?Sized> Forget for &Referred {
    fn forget(self) {}
}

/// One a cell holds lets go of what the value of a place of the program's holds
/// (`cells/referred.rs`).
impl<Referred: Forget> Forget for &mut Referred {
    fn forget(self) {
        if super::cells::referred::in_cell() {
            super::cells::referred::forget(self);
        }
    }
}

impl Forget for &mut str {
    fn forget(self) {}
}

impl<Element> Forget for &mut [Element] {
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

    fn walk(&self, walker: &mut Walker) {
        walker.through(&**self);
    }
}

impl<Element: Forget> Forget for Box<[Element]> {
    fn forget(self) {
        self.into_vec().forget();
    }

    fn walk(&self, walker: &mut Walker) {
        self.iter().for_each(|element| walker.visit(element));
    }
}

impl<Element: Forget> Forget for Vec<Element> {
    fn forget(self) {
        self.into_iter().for_each(Forget::forget);
    }

    fn walk(&self, walker: &mut Walker) {
        self.iter().for_each(|element| walker.visit(element));
    }
}

impl<Element: Forget, const LENGTH: usize> Forget for [Element; LENGTH] {
    fn forget(self) {
        // By value in every edition, as the method is from 2021's on alone.
        IntoIterator::into_iter(self).for_each(Forget::forget);
    }

    fn walk(&self, walker: &mut Walker) {
        self.iter().for_each(|element| walker.visit(element));
    }
}

impl<Value: Forget> Forget for Option<Value> {
    fn forget(self) {
        if let Some(value) = self {
            value.forget();
        }
    }

    fn walk(&self, walker: &mut Walker) {
        self.iter().for_each(|value| walker.visit(value));
    }
}

impl<Value: Forget> Forget for Poll<Value> {
    fn forget(self) {
        if let Self::Ready(value) = self {
            value.forget();
        }
    }

    fn walk(&self, walker: &mut Walker) {
        if let Self::Ready(value) = self {
            walker.visit(value);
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

    fn walk(&self, walker: &mut Walker) {
        match self {
            Ok(value) => walker.visit(value),
            Err(failure) => walker.visit(failure),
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

    fn walk(&self, walker: &mut Walker) {
        match self {
            std::ops::ControlFlow::Continue(value) => walker.visit(value),
            std::ops::ControlFlow::Break(value) => walker.visit(value),
        }
    }
}

impl<Index: Forget> Forget for Range<Index> {
    fn forget(self) {
        self.start.forget();
        self.end.forget();
    }

    fn walk(&self, walker: &mut Walker) {
        walker.visit(&self.start);
        walker.visit(&self.end);
    }
}
