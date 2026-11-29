//@ backend: swift
// A framework the build's platform does not have: AppKit is the Mac's, and the build is for iOS.

pub enum Absent {}

#[cfg_attr(rydshift, rydshift_tool::apple(class = "AppKit.NSPasteboard"))]
pub struct Pasteboard {
    absent: Absent,
}

impl Pasteboard {
    #[cfg_attr(rydshift, rydshift_tool::apple(property = "name"))]
    pub fn name(&self) -> String {
    //~^ ERROR rydshift: `AppKit` is not a framework of iOS, which the build is for
        match self.absent {}
    }
}

pub fn named(pasteboard: &Pasteboard) -> String {
//~^ ERROR rydshift: `AppKit` is not a framework of iOS, which the build is for
    pasteboard.name()
}

/// The Mac's alone.
#[cfg_attr(rydshift, rydshift_tool::apple(class = "Foundation.NSAppleScript", available = "macOS 15.0"))]
pub struct Script {
    absent: Absent,
}

impl Script {
    #[cfg_attr(rydshift, rydshift_tool::apple(property = "source"))]
    pub fn source(&self) -> String {
    //~^ ERROR rydshift: `Foundation.NSAppleScript` is not on iOS, which the build is for
        match self.absent {}
    }
}

#[cfg_attr(rydshift, rydshift_tool::apple(class = "Foundation.ProcessInfo"))]
pub struct Process {
    absent: Absent,
}

impl Process {
    /// The Mac's alone, of a class every platform has.
    #[cfg_attr(rydshift, rydshift_tool::apple(property = "automaticTerminationSupportEnabled", available = "macOS 15.0"))]
    pub fn terminates(&self) -> bool {
    //~^ ERROR rydshift: this binding is not on iOS, which the build is for
        match self.absent {}
    }
}
