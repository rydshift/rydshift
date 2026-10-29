//! What the fixtures bind of SwiftUI: a protocol a type conforms to itself, whose builder makes
//! tuples and `()` views, views of the platform's, one of them generic and built of content, and a
//! modifier, which gives a view only SwiftUI knows the type of.

use std::marker::PhantomData;

use rydshift::apple::host::{Absent, MainThread, Platform};

/// `SwiftUI.View`, which a type conforms to itself, and whose builder makes a tuple of views a
/// `TupleView` and `()` an `EmptyView`.
#[cfg_attr(
    rydshift,
    rydshift_tool::apple(
        protocol = "SwiftUI.View",
        tuple = "SwiftUI.TupleView",
        empty = "SwiftUI.EmptyView"
    )
)]
pub trait View: Sized {
    #[cfg_attr(rydshift, rydshift_tool::apple(requirement = "body", property))]
    fn body(&self, main: MainThread) -> impl View;
}

/// `SwiftUI.Text`.
#[cfg_attr(rydshift, rydshift_tool::apple(structure = "SwiftUI.Text"))]
#[derive(Clone, Copy)]
pub struct Text {
    absent: Absent,
}

impl Text {
    /// `SwiftUI.Text.init(verbatim:)`: `content`, never looked up as a localization's key.
    #[cfg_attr(rydshift, rydshift_tool::apple(init = "init(verbatim:)"))]
    pub fn verbatim(platform: Platform, content: &str) -> Text {
        let _ = content;
        platform.never()
    }
}

/// The platform's own conformance, which native code needs to type-check.
impl View for Text {
    fn body(&self, main: MainThread) -> impl View {
        let _ = self.absent;
        main.never::<Text>()
    }
}

/// `some SwiftUI.View`: a view only SwiftUI knows the type of, which a modifier gives. Natively it
/// is what the modifier gives, and every opaque type of the platform's reveals it.
#[cfg_attr(rydshift, rydshift_tool::apple(opaque = "SwiftUI.View"))]
pub struct SomeView {
    absent: Absent,
}

/// The platform's own conformance, which native code needs to type-check.
impl View for SomeView {
    fn body(&self, main: MainThread) -> impl View {
        let _ = self.absent;
        main.never::<SomeView>()
    }
}

/// `SwiftUI.View.padding(_:)`: `view` with `length` of room around it.
#[cfg_attr(rydshift, rydshift_tool::apple(method = "padding(_:)"))]
pub fn padded<V: View>(view: V, platform: Platform, length: f64) -> impl View {
    let _ = (view, length);
    platform.never::<SomeView>()
}

/// The builder's conformance of a pair of views, which native code needs to type-check.
impl<First: View, Second: View> View for (First, Second) {
    fn body(&self, main: MainThread) -> impl View {
        main.never::<SomeView>()
    }
}

/// `SwiftUI.VStack`: views one above another.
#[cfg_attr(rydshift, rydshift_tool::apple(structure = "SwiftUI.VStack"))]
pub struct VStack<Content: View> {
    absent: Absent,
    content: PhantomData<Content>,
}

impl<Content: View> VStack<Content> {
    /// `SwiftUI.VStack.init(content:)`: `content`, its views one above another.
    #[cfg_attr(
        rydshift,
        rydshift_tool::apple(init = "init(content:)", builder = "content")
    )]
    pub fn new(platform: Platform, content: Content) -> VStack<Content> {
        let _ = content;
        platform.never()
    }
}

/// The platform's own conformance, which native code needs to type-check.
impl<Content: View> View for VStack<Content> {
    fn body(&self, main: MainThread) -> impl View {
        let _ = (self.absent, self.content);
        main.never::<SomeView>()
    }
}
