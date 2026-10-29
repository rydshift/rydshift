//@ backend: swift
// A view that runs code as it is dropped: SwiftUI copies a view as it likes, and drops each copy
// without running Rust's.

use ui::{MainThread, Text, View};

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
}

pub struct Noisy;

impl Drop for Noisy {
    fn drop(&mut self) {
        println!("dropped");
    }
}

pub struct Loud {
    pub noisy: Noisy,
}

impl View for Loud {
//~^ ERROR rydshift: `Loud` conforms to `SwiftUI.View`, whose values Swift copies as it likes, and runs code as it is dropped
    fn body(&self, main: MainThread) -> impl View {
        Text::verbatim(main, "loud")
    }
}
