//@ backend: swift
// Initializers a trait's protocol requires that are not ones a conformer can meet, and floats a
// binding says it measures in `CGFloat` that are not floats.

pub mod ui {
    pub enum Absent {}

    #[cfg_attr(rydshift, rydshift_tool::apple(platform))]
    pub struct Platform {
        absent: Absent,
    }

    #[cfg_attr(rydshift, rydshift_tool::apple(main_thread))]
    pub struct MainThread {
        pub absent: Absent,
    }

    #[cfg_attr(rydshift, rydshift_tool::apple(protocol = "SwiftUI.App"))]
    pub trait App: Sized {
        #[cfg_attr(rydshift, rydshift_tool::apple(requirement = "init()"))]
        fn new(main: MainThread) -> Option<Self>;
        //~^ ERROR rydshift: a requirement that is an initializer takes its proofs alone and gives `Self`
    }

    #[cfg_attr(rydshift, rydshift_tool::apple(adapter = "AppKit.NSWindowDelegate"))]
    pub trait Delegate: Sized + 'static {
        #[cfg_attr(rydshift, rydshift_tool::apple(requirement = "init()"))]
        fn new(main: MainThread) -> Self;
        //~^ ERROR rydshift: an adapter is made by `new`, and meets no initializer of its protocol
    }

    #[cfg_attr(rydshift, rydshift_tool::apple(structure = "SwiftUI.Text"))]
    pub struct Text {
        pub absent: Absent,
    }

    impl Text {
        #[cfg_attr(rydshift, rydshift_tool::apple(init = "init(verbatim:)", measured = "verbatim"))]
        pub fn verbatim(platform: Platform, verbatim: &str) -> Text {
        //~^ ERROR rydshift: `measured` names an argument of `str`, which holds no `f64` Swift measures in `CGFloat`
            let _ = verbatim;
            match platform.absent {}
        }
    }
}
