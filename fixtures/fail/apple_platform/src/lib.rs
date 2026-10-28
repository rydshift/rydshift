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
