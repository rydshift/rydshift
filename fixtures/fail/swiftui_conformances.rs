//@ backend: swift
// What conforms to a protocol of Swift's itself, or is bounded by one, that does not fit it.

use ui::{MainThread, Text, View, padded};

/// What the fixture binds of SwiftUI, in a module of its own: where the fields are not seen,
/// rustc does not take a value of a binding's type for one that cannot exist.
pub mod ui {
    use std::marker::PhantomData;

    pub enum Absent {}

    /// What a body that takes a proof gives natively: nothing, since no proof exists.
    fn unmade<T>(absent: &Absent) -> T {
        match *absent {}
    }

    #[cfg_attr(rydshift, rydshift_tool::apple(main_thread))]
    pub struct MainThread {
        absent: Absent,
        local: PhantomData<*const ()>,
    }

    #[cfg_attr(rydshift, rydshift_tool::apple(protocol = "SwiftUI.View"))]
    pub trait View: Sized {
        #[cfg_attr(rydshift, rydshift_tool::apple(requirement = "body", property))]
        fn body(&self, main: MainThread) -> impl View;
    }

    #[cfg_attr(rydshift, rydshift_tool::apple(structure = "SwiftUI.Text"))]
    pub struct Text {
        absent: Absent,
    }

    impl Text {
        #[cfg_attr(rydshift, rydshift_tool::apple(init = "init(verbatim:)"))]
        pub fn verbatim(main: MainThread, content: &str) -> Text {
            let _ = (content, main.local);
            unmade(&main.absent)
        }
    }

    impl View for Text {
        fn body(&self, main: MainThread) -> impl View {
            let _ = main;
            unmade::<Text>(&self.absent)
        }
    }

    #[cfg_attr(rydshift, rydshift_tool::apple(opaque = "SwiftUI.View"))]
    pub struct SomeView {
        absent: Absent,
    }

    impl View for SomeView {
        fn body(&self, main: MainThread) -> impl View {
            let _ = main;
            unmade::<SomeView>(&self.absent)
        }
    }

    /// A trait of Rust's, which Swift knows nothing of.
    pub trait Shown {}

    impl Shown for SomeView {}

    #[cfg_attr(rydshift, rydshift_tool::apple(method = "padding(_:)"))]
    pub fn padded<V: View>(view: V, main: MainThread, length: f64) -> impl View + Shown {
    //~^ ERROR rydshift: an opaque type bounded by a protocol of Swift's is bounded by such protocols and markers alone
        let _ = (view, length);
        unmade::<SomeView>(&main.absent)
    }

    #[cfg_attr(rydshift, rydshift_tool::apple(protocol = "SwiftUI.View"))]
    pub trait Labelled: Sized {
        #[cfg_attr(rydshift, rydshift_tool::apple(requirement = "body"))]
        //~^ ERROR rydshift: a requirement that is a property is named alone
        fn body(&self, main: MainThread) -> u8;
    }

}

impl View for u32 {
//~^ ERROR rydshift: an impl of `ui::View`, which stands for a protocol of Swift's, is of a type of the crate's
    fn body(&self, main: MainThread) -> impl View {
        Text::verbatim(main, "number")
    }
}

pub fn described(main: MainThread, other: MainThread) -> bool {
    let shown = padded(Text::verbatim(main, "described"), other, 1.0);
    let _ = shown;
    true
}
