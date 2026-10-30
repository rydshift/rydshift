//! A view of AppKit's or UIKit's in SwiftUI's content, through `RydshiftApple`'s `HostedNSView` and
//! `HostedUIView`: SwiftUI's `NSViewRepresentable` and `UIViewRepresentable`, over a closure that
//! makes the view once SwiftUI shows it and one it is handed each time SwiftUI updates the content
//! it is in.

use std::marker::PhantomData;

use crate::apple::host::{Absent, MainThread};
use crate::apple::swiftui::{SomeView, View};

/// A view of AppKit's in SwiftUI's content.
#[cfg(feature = "appkit")]
#[cfg_attr(
    rydshift,
    rydshift_tool::apple(structure = "RydshiftApple.HostedNSView")
)]
pub struct HostedNsView {
    absent: Absent,
    local: PhantomData<*const ()>,
}

#[cfg(feature = "appkit")]
impl HostedNsView {
    /// The view `make` makes, which `update` is handed each time SwiftUI updates it.
    #[cfg_attr(
        rydshift,
        rydshift_tool::apple(init = "init(make:update:)", main_actor, callback = "main")
    )]
    pub fn new(
        main: MainThread,
        make: Box<dyn FnMut() -> crate::apple::appkit::NsView>,
        update: Box<dyn FnMut(crate::apple::appkit::NsView)>,
    ) -> HostedNsView {
        let _ = (make, update);
        main.never()
    }
}

#[cfg(feature = "appkit")]
impl Clone for HostedNsView {
    #[cfg_attr(rydshift, rydshift_tool::apple(identity))]
    fn clone(&self) -> Self {
        let _ = self.local;
        match self.absent {}
    }
}

/// The platform's own conformance of `RydshiftApple.HostedNSView` to `SwiftUI.View`.
#[cfg(feature = "appkit")]
impl View for HostedNsView {
    fn body(&self, main: MainThread) -> impl View {
        let _ = (self.absent, self.local);
        main.never::<SomeView>()
    }
}

/// A view of UIKit's in SwiftUI's content.
#[cfg(feature = "uikit")]
#[cfg_attr(
    rydshift,
    rydshift_tool::apple(structure = "RydshiftApple.HostedUIView")
)]
pub struct HostedUiView {
    absent: Absent,
    local: PhantomData<*const ()>,
}

#[cfg(feature = "uikit")]
impl HostedUiView {
    /// The view `make` makes, which `update` is handed each time SwiftUI updates it.
    #[cfg_attr(
        rydshift,
        rydshift_tool::apple(init = "init(make:update:)", main_actor, callback = "main")
    )]
    pub fn new(
        main: MainThread,
        make: Box<dyn FnMut() -> crate::apple::uikit::UiView>,
        update: Box<dyn FnMut(crate::apple::uikit::UiView)>,
    ) -> HostedUiView {
        let _ = (make, update);
        main.never()
    }
}

#[cfg(feature = "uikit")]
impl Clone for HostedUiView {
    #[cfg_attr(rydshift, rydshift_tool::apple(identity))]
    fn clone(&self) -> Self {
        let _ = self.local;
        match self.absent {}
    }
}

/// The platform's own conformance of `RydshiftApple.HostedUIView` to `SwiftUI.View`.
#[cfg(feature = "uikit")]
impl View for HostedUiView {
    fn body(&self, main: MainThread) -> impl View {
        let _ = (self.absent, self.local);
        main.never::<SomeView>()
    }
}
