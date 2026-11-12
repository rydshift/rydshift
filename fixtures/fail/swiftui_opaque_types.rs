//@ backend: swift
// A value of an opaque type of Swift's where Swift must be told its type: a closure's parameter
// and a value declared before it is made. Only the declaration that gives an opaque type can
// spell it, and `some View` names no type of a parameter or a variable without its value.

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

pub fn shown(main: MainThread, other: MainThread) {
    let show = |view| {
    //~^ ERROR rydshift: Swift cannot name the opaque type a value here is of, which only the declaration that gives it names: bind the value where it is made
        let _ = view;
    };
    show(padded(Text::verbatim(main, "a"), other, 1.0));
}

pub fn chosen(main: MainThread, other: MainThread, wide: bool) {
    let view;
    //~^ ERROR rydshift: Swift cannot name the opaque type a value here is of, which only the declaration that gives it names: bind the value where it is made
    if wide {
        view = padded(Text::verbatim(main, "b"), other, 2.0);
    } else {
        view = padded(Text::verbatim(main, "c"), other, 3.0);
    }
    let _ = view;
}

fn main() {}
