//@ backend: swift
// Traits that stand for protocols of Swift's, and bindings of their builders' content, whose
// attributes do not say what they are.

pub mod ui {
    pub enum Absent {}

    #[cfg_attr(rydshift, rydshift_tool::apple(platform))]
    pub struct Platform {
        absent: Absent,
    }

    #[cfg_attr(rydshift, rydshift_tool::apple(protocol = "SwiftUI.View", adapter = "AppKit.NSWindowDelegate"))]
    //~^ ERROR rydshift: a trait stands for one protocol of Swift's
    pub trait Twice {}

    #[cfg_attr(rydshift, rydshift_tool::apple(tuple = "SwiftUI.TupleView"))]
    //~^ ERROR rydshift: a trait's attribute names the protocol it stands for
    pub trait Unnamed {}

    #[cfg_attr(rydshift, rydshift_tool::apple(protocol = "SwiftUI.View", tuple = "SwiftUI.TupleView"))]
    //~^ ERROR rydshift: a protocol's builders are named both
    pub trait Half {}

    #[cfg_attr(rydshift, rydshift_tool::apple(protocol = "SwiftUI.View", tuple = "SwiftUI.TupleView", empty = "SwiftUI.EmptyView"))]
    pub trait Made: Sized {
        #[cfg_attr(rydshift, rydshift_tool::apple(requirement = "init()"))]
        fn new(platform: Platform) -> Self;
        //~^ ERROR rydshift: a protocol whose builder makes conformers of tuples requires no initializer, which makes none of a tuple
    }

    #[cfg_attr(rydshift, rydshift_tool::apple(structure = "SwiftUI.Text"))]
    pub struct Text {
        pub absent: Absent,
    }

    impl Text {
        #[cfg_attr(rydshift, rydshift_tool::apple(init = "init(verbatim:)", builder = "verbatim"))]
        pub fn verbatim(platform: Platform, verbatim: &str) -> Text {
        //~^ ERROR rydshift: `builder = "verbatim"` names an argument of a type parameter a protocol with builders bounds
            let _ = verbatim;
            match platform.absent {}
        }
    }
}
