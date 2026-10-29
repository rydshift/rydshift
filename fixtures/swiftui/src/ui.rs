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

/// `SwiftUI.State`: a value SwiftUI keeps for a view across its bodies, read and written on the
/// main thread.
#[cfg_attr(rydshift, rydshift_tool::apple(structure = "SwiftUI.State"))]
pub struct State<Value> {
    absent: Absent,
    value: PhantomData<Value>,
}

impl<Value: Copy> State<Value> {
    /// `SwiftUI.State.init(initialValue:)`.
    #[cfg_attr(rydshift, rydshift_tool::apple(init = "init(initialValue:)"))]
    pub fn new(platform: Platform, initial: Value) -> State<Value> {
        let _ = initial;
        platform.never()
    }

    /// `SwiftUI.State.wrappedValue`.
    #[cfg_attr(rydshift, rydshift_tool::apple(property = "wrappedValue", main_actor))]
    pub fn get(&self, main: MainThread) -> Value {
        let _ = (self.absent, self.value);
        main.never()
    }

    /// Sets `SwiftUI.State.wrappedValue`.
    #[cfg_attr(
        rydshift,
        rydshift_tool::apple(property = "wrappedValue", set, main_actor)
    )]
    pub fn set(&self, main: MainThread, value: Value) {
        let _ = value;
        main.never()
    }
}

impl<Value> Clone for State<Value> {
    #[cfg_attr(rydshift, rydshift_tool::apple(identity))]
    fn clone(&self) -> Self {
        match self.absent {}
    }
}

/// `SwiftUI.Button`: a control that runs its action when pressed.
#[cfg_attr(rydshift, rydshift_tool::apple(structure = "SwiftUI.Button"))]
pub struct Button<Label: View> {
    absent: Absent,
    label: PhantomData<Label>,
}

impl<Label: View> Button<Label> {
    /// `SwiftUI.Button.init(action:label:)`: `label`, which runs `action` when pressed.
    #[cfg_attr(
        rydshift,
        rydshift_tool::apple(
            init = "init(action:label:)",
            main_actor,
            callback = "main",
            builder = "label"
        )
    )]
    pub fn new(main: MainThread, action: Box<dyn FnMut()>, label: Label) -> Button<Label> {
        let _ = (action, label);
        main.never()
    }
}

/// The platform's own conformance, which native code needs to type-check.
impl<Label: View> View for Button<Label> {
    fn body(&self, main: MainThread) -> impl View {
        let _ = (self.absent, self.label);
        main.never::<SomeView>()
    }
}
