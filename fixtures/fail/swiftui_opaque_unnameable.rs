//@ backend: swift
// An opaque type where Swift must be told a value's type: a closure's parameter, whose type only
// the declaration that gives the value names.

use ui::{MainThread, Text, padded};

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

    #[cfg_attr(rydshift, rydshift_tool::apple(method = "padding(_:)"))]
    pub fn padded<V: View>(view: V, main: MainThread, length: f64) -> impl View {
        let _ = (view, length);
        unmade::<SomeView>(&main.absent)
    }
}

pub fn shown(main: MainThread, other: MainThread) -> bool {
    let view = padded(Text::verbatim(main, "hello"), other, 1.0);
    let keep = |made| {
    //~^ ERROR rydshift: Swift cannot name the opaque type a value here is of, which only the declaration that gives it names
        let _ = made;
        true
    };
    keep(view)
}
