//@ backend: swift
// Content of a type of the crate's that Swift cannot hold as content: under a bound only the
// impl's proof meets, held by generic code other than as itself, held by a value that conforms
// for what it holds, and an app Rust drops something of, which the platform makes itself.

use ui::{App, MainThread, Platform, Text, VStack, View};

/// What the fixture binds of SwiftUI, in a module of its own: where the fields are not seen,
/// rustc does not take a value of a binding's type for one that cannot exist.
pub mod ui {
    use std::marker::PhantomData;

    #[derive(Clone, Copy)]
    pub enum Absent {}

    fn unmade<T>(absent: &Absent) -> T {
        match *absent {}
    }

    #[cfg_attr(rydshift, rydshift_tool::apple(platform))]
    #[derive(Clone, Copy)]
    pub struct Platform {
        absent: Absent,
    }

    #[cfg_attr(rydshift, rydshift_tool::apple(main_thread))]
    pub struct MainThread {
        absent: Absent,
        local: PhantomData<*const ()>,
    }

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

    impl<A: View, B: View> View for (A, B) {
        fn body(&self, main: MainThread) -> impl View {
            let _ = main.local;
            unmade::<Text>(&main.absent)
        }
    }

    #[cfg_attr(rydshift, rydshift_tool::apple(protocol = "SwiftUI.App"))]
    pub trait App: Sized {
        #[cfg_attr(rydshift, rydshift_tool::apple(requirement = "init()"))]
        fn new(main: MainThread) -> Self;
    }

    #[cfg_attr(rydshift, rydshift_tool::apple(structure = "SwiftUI.Text"))]
    pub struct Text {
        absent: Absent,
    }

    impl Text {
        #[cfg_attr(rydshift, rydshift_tool::apple(init = "init(verbatim:)"))]
        pub fn verbatim(platform: Platform, content: &str) -> Text {
            let _ = content;
            unmade(&platform.absent)
        }
    }

    impl View for Text {
        fn body(&self, main: MainThread) -> impl View {
            let _ = main;
            unmade::<Text>(&self.absent)
        }
    }

    #[cfg_attr(rydshift, rydshift_tool::apple(structure = "SwiftUI.VStack"))]
    pub struct VStack<Content> {
        absent: Absent,
        content: PhantomData<Content>,
    }

    impl<Content: View> VStack<Content> {
        #[cfg_attr(
            rydshift,
            rydshift_tool::apple(init = "init(content:)", builder = "content")
        )]
        pub fn of(platform: Platform, content: Content) -> VStack<Content> {
            let _ = content;
            unmade(&platform.absent)
        }
    }

    impl<Content: View> View for VStack<Content> {
        fn body(&self, main: MainThread) -> impl View {
            let _ = (main, self.content);
            unmade::<Text>(&self.absent)
        }
    }
}

pub trait Shown {
    fn shown(&self) -> &str;
}

pub struct Bounded<T> {
    platform: Platform,
    value: T,
}

impl<T: Shown> View for Bounded<T> {
    fn body(&self, main: MainThread) -> impl View {
        let _ = main;
        Text::verbatim(self.platform, self.value.shown())
    }
}

pub fn bounded<T: Shown>(platform: Platform, value: T) -> bool {
    let stack = VStack::of(platform, Bounded { platform, value });
    //~^ ERROR rydshift: content of a type that conforms under a bound by a trait of Rust's, whose impl a builder is not handed
    let _ = stack;
    true
}

pub struct Dropping {
    platform: Platform,
}

impl Drop for Dropping {
    fn drop(&mut self) {
        println!("dropped");
    }
}

impl View for Dropping {
    fn body(&self, main: MainThread) -> impl View {
        let _ = main;
        Text::verbatim(self.platform, "dropping")
    }
}

fn same<V: View>(view: V) -> V {
    view
}

pub fn given(platform: Platform) -> bool {
    let view = same(Dropping { platform });
    //~^ ERROR rydshift: generic code holds its content other than as itself, and what a builder makes of content is handed to it made
    let _ = view;
    true
}

pub struct Around<V> {
    inner: V,
}

impl<V: View> View for Around<V> {
    fn body(&self, main: MainThread) -> impl View {
        let _ = &self.inner;
        unseen(main)
    }
}

fn unseen(main: MainThread) -> Text {
    let _ = main;
    loop {}
}

pub fn around(platform: Platform) -> bool {
    let stack = VStack::of(
    //~^ ERROR rydshift: a value conforms here for what it holds, which conforms only as its builder or its own impl makes it
        platform,
        Around {
            inner: Dropping { platform },
        },
    );
    let _ = stack;
    true
}

pub struct Acting {
    action: Box<dyn Fn()>,
}

impl App for Acting {
//~^ ERROR rydshift: the platform makes this conformer itself, and holds one that drops a value of Rust's, or is of one type at some of its arguments, in a box Rust makes
    fn new(main: MainThread) -> Acting {
        let _ = main;
        Acting {
            action: Box::new(|| ()),
        }
    }
}

pub fn act(acting: &Acting) {
    (acting.action)();
}
