//@ backend: swift
// Traits that stand for protocols of Swift's, and requirements, impls, adapters and calls that do
// not fit them.

use std::marker::PhantomData;

pub enum Absent {}

#[cfg_attr(rydshift, rydshift_tool::apple(main_thread))]
pub struct MainThread {
    pub absent: Absent,
    pub local: PhantomData<*const ()>,
}

#[cfg_attr(rydshift, rydshift_tool::apple(token, available = "macOS 26.0"))]
pub struct Tahoe {
    pub absent: Absent,
}

#[cfg_attr(rydshift, rydshift_tool::apple(class = "AppKit.NSWindow", main_actor))]
pub struct Window {
    pub absent: Absent,
    pub local: PhantomData<*const ()>,
}

#[cfg_attr(rydshift, rydshift_tool::apple(protocol = "AppKit.NSWindowDelegate", main_actor))]
pub struct AnyWindowDelegate {
    pub absent: Absent,
    pub local: PhantomData<*const ()>,
}

impl AnyWindowDelegate {
    #[cfg_attr(rydshift, rydshift_tool::apple(adapt))]
    pub fn new<T: WindowDelegate>(main: MainThread, value: T) -> AnyWindowDelegate {
        let _ = value;
        match main.absent {}
    }

    #[cfg_attr(rydshift, rydshift_tool::apple(adapt))]
    pub fn of_number(main: MainThread, value: u32) -> AnyWindowDelegate {
    //~^ ERROR rydshift: an adapter is of a value whose type's bound is a trait that stands for a protocol of Swift's
        let _ = value;
        match main.absent {}
    }

    #[cfg_attr(rydshift, rydshift_tool::apple(adapt))]
    pub fn unproved<T: WindowDelegate>(value: T) -> AnyWindowDelegate {
    //~^ ERROR rydshift: `AnyWindowDelegate::unproved` runs on the main actor, and takes `MainThread`
        let _ = value;
        loop {}
    }

    #[cfg_attr(rydshift, rydshift_tool::apple(adapt))]
    pub fn of_window<T: WindowDelegate>(main: MainThread, value: T) -> Window {
    //~^ ERROR rydshift: an adapter's binding takes `MainThread` and a value of its type parameter, and gives the protocol's `any`
        let _ = value;
        match main.absent {}
    }

    #[cfg_attr(rydshift, rydshift_tool::apple(adapt, throws))]
    //~^ ERROR rydshift: an adapter's binding says only `adapt`, and where and since when it is
    pub fn throwing<T: WindowDelegate>(main: MainThread, value: T) -> AnyWindowDelegate {
        let _ = value;
        match main.absent {}
    }
}

#[cfg_attr(rydshift, rydshift_tool::apple(adapter = "AppKit.NSWindowDelegate"))]
pub trait WindowDelegate: Sized + 'static {
    #[cfg_attr(rydshift, rydshift_tool::apple(requirement = "windowShouldClose(_:)"))]
    fn window_should_close(&self, main: MainThread, sender: Window) -> bool {
        let _ = sender;
        match main.absent {}
    }
}

#[cfg_attr(rydshift, rydshift_tool::apple(adapter = "AppKit.NSWindowDelegate"))]
pub trait Unlabelled: Sized + 'static {
    #[cfg_attr(rydshift, rydshift_tool::apple(requirement = "windowDidResize()"))]
    fn window_did_resize(&self, main: MainThread, sender: Window);
    //~^ ERROR rydshift: a requirement takes the arguments its name labels, after its proofs
}

#[cfg_attr(rydshift, rydshift_tool::apple(adapter = "AppKit.NSWindowDelegate"))]
pub trait Exclusive: Sized + 'static {
    #[cfg_attr(rydshift, rydshift_tool::apple(requirement = "windowDidResize(_:)"))]
    fn window_did_resize(&mut self, main: MainThread, sender: Window);
    //~^ ERROR rydshift: a requirement is a method of `&self`: the platform may call the adapter again while it runs
}

#[cfg_attr(rydshift, rydshift_tool::apple(adapter = "AppKit.NSWindowDelegate"))]
pub trait Unmarked: Sized + 'static {
    fn window_did_resize(&self, main: MainThread, sender: Window);
    //~^ ERROR rydshift: a method of a trait that stands for a protocol of Swift's is a requirement of it
}

#[cfg_attr(rydshift, rydshift_tool::apple(adapter = "AppKit.NSWindowDelegate"))]
pub trait Constant: Sized + 'static {
    const NAME: &'static str;
    //~^ ERROR rydshift: a trait that stands for a protocol of Swift's has only the protocol's requirements
}

#[cfg_attr(rydshift, rydshift_tool::apple(adapter = "AppKit.NSWindowDelegate"))]
pub trait Newer: Sized + 'static {
    #[cfg_attr(rydshift, rydshift_tool::apple(requirement = "windowDidResize(_:)"))]
    fn window_did_resize(&self, since: Tahoe, sender: Window);
    //~^ ERROR rydshift: the platform hands a requirement no token of availability
}

#[cfg_attr(rydshift, rydshift_tool::apple(adapter = "AppKit.NSWindowDelegate"))]
pub trait Borrowing: Sized + 'static {
    #[cfg_attr(rydshift, rydshift_tool::apple(requirement = "windowTitle(_:)"))]
    fn window_title(&self, main: MainThread, sender: Window) -> &str;
    //~^ ERROR rydshift: a requirement gives `&str`, a borrow: what it gives the platform is a value
}

pub struct Plain;

impl WindowDelegate for Plain {}

pub struct Wrapper<T>(pub T);

impl<T: 'static> WindowDelegate for Wrapper<T> {}
//~^ ERROR rydshift: an impl of `WindowDelegate`, which stands for a protocol of Swift's, is of one type of the crate's, and not generic

impl WindowDelegate for Window {}
//~^ ERROR rydshift: an impl of `WindowDelegate`, which stands for a protocol of Swift's, is of one type of the crate's, and not generic

pub fn asked(main: MainThread, window: Window) -> bool {
    Plain.window_should_close(main, window)
    //~^ ERROR rydshift: `WindowDelegate::window_should_close` is a requirement of a protocol of Swift's, called where no impl that writes it is known
}

pub fn asked_through<T: WindowDelegate>(delegate: &T, main: MainThread, window: Window) -> bool {
    delegate.window_should_close(main, window)
    //~^ ERROR rydshift: `WindowDelegate::window_should_close` is a requirement of a protocol of Swift's, called where no impl that writes it is known
}

pub fn adapted(main: MainThread) -> AnyWindowDelegate {
    AnyWindowDelegate::new(main, Plain)
}
