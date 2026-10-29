//! One of two views, through `RydshiftApple`'s `Either`, whose body SwiftUI's builder makes of a
//! `switch`: SwiftUI tells the two apart, so what it holds of the one shown is its own.

use std::marker::PhantomData;

use crate::apple::host::{Absent, MainThread, Platform};
use crate::apple::swiftui::{SomeView, View};

/// The first view or the second.
#[cfg_attr(rydshift, rydshift_tool::apple(structure = "RydshiftApple.Either"))]
pub struct Either<First: View, Second: View> {
    absent: Absent,
    first: PhantomData<First>,
    second: PhantomData<Second>,
}

impl<First: View, Second: View> Either<First, Second> {
    /// `view`, shown as the first.
    #[cfg_attr(rydshift, rydshift_tool::apple(init = "init(first:)"))]
    pub fn first(platform: Platform, view: First) -> Either<First, Second> {
        let _ = view;
        platform.never()
    }

    /// `view`, shown as the second.
    #[cfg_attr(rydshift, rydshift_tool::apple(init = "init(second:)"))]
    pub fn second(platform: Platform, view: Second) -> Either<First, Second> {
        let _ = view;
        platform.never()
    }
}

impl<First: View, Second: View> Clone for Either<First, Second> {
    #[cfg_attr(rydshift, rydshift_tool::apple(identity))]
    fn clone(&self) -> Self {
        let _ = (self.first, self.second);
        match self.absent {}
    }
}

/// The platform's own conformance of `RydshiftApple.Either` to `SwiftUI.View`.
impl<First: View, Second: View> View for Either<First, Second> {
    fn body(&self, main: MainThread) -> impl View {
        let _ = (self.absent, self.first, self.second);
        main.never::<SomeView>()
    }
}
