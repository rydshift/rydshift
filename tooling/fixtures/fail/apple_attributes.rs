//@ backend: swift
// What an Apple attribute says is checked where it is written, whether its item is used or not.

pub enum Absent {}

#[cfg_attr(rydshift, rydshift_tool::apple(class = "NSString"))]
//~^ ERROR rydshift: `NSString` is not a Swift type: `Module.Name`
pub struct Unqualified {
    pub absent: Absent,
}

#[cfg_attr(rydshift, rydshift_tool::apple(class = "Foundation.NSString", structure = "Foundation.URL"))]
//~^ ERROR rydshift: an Apple type is one kind of type, said once
pub struct Twice {
    pub absent: Absent,
}

#[cfg_attr(rydshift, rydshift_tool::apple(main_actor))]
//~^ ERROR rydshift: an Apple type says what kind of type it is
pub struct Kindless {
    pub absent: Absent,
}

#[cfg_attr(rydshift, rydshift_tool::apple(structure = "Foundation.URL", main_actor))]
//~^ ERROR rydshift: `main_actor` is not said of this kind of Apple type
pub struct IsolatedStructure {
    pub absent: Absent,
}

#[cfg_attr(rydshift, rydshift_tool::apple(interface = "Thing"))]
//~^ ERROR rydshift: `interface` is not a host attribute of a struct
pub struct Webby {
    pub absent: Absent,
}

#[cfg_attr(rydshift, rydshift_tool::apple(token))]
//~^ ERROR rydshift: a token says what it proves: `available = ".."`
pub struct Unproved {
    pub absent: Absent,
}

#[cfg_attr(rydshift, rydshift_tool::apple(token, available = "visionOS 26.0"))]
//~^ ERROR rydshift: `visionOS 26.0` is not where something is
pub struct Elsewhere {
    pub absent: Absent,
}

#[cfg_attr(rydshift, rydshift_tool::apple(class = "Foundation.NSDateComponents", available = "macOS 26.0"))]
//~^ ERROR rydshift: a type is bound only where the oldest version the runtime supports has it
pub struct Newer {
    pub absent: Absent,
}

#[cfg_attr(rydshift, rydshift_tool::apple(cases = "Foundation.ComparisonResult"))]
pub enum Order {
    #[cfg_attr(rydshift, rydshift_tool::apple(case = "ordered-same"))]
    //~^ ERROR rydshift: `ordered-same` is not a Swift name
    Same,
}

#[cfg_attr(rydshift, rydshift_tool::apple(class = "Foundation.NSString"))]
pub struct Text {
    absent: Absent,
}

impl Text {
    #[cfg_attr(rydshift, rydshift_tool::apple(init = "new(string:)"))]
    //~^ ERROR rydshift: an initializer is spelled `init(..)`
    pub fn made(&self) {
        match self.absent {}
    }

    #[cfg_attr(rydshift, rydshift_tool::apple(method = "append"))]
    //~^ ERROR rydshift: `append` is not a Swift name with its labels: `name(label:_:)`
    pub fn append(&self) {
        match self.absent {}
    }

    #[cfg_attr(rydshift, rydshift_tool::apple(subscript = "item(_:)"))]
    //~^ ERROR rydshift: a subscript is spelled `subscript(..)`
    pub fn item(&self) {
        match self.absent {}
    }

    #[cfg_attr(rydshift, rydshift_tool::apple(method = "length()", set))]
    //~^ ERROR rydshift: `set` is said of a property or a subscript
    pub fn length(&self) {
        match self.absent {}
    }

    #[cfg_attr(rydshift, rydshift_tool::apple(property = "length", main_actor, nonisolated))]
    //~^ ERROR rydshift: a binding runs on the main actor or is nonisolated, and says so once
    pub fn counted(&self) {
        match self.absent {}
    }

    #[cfg_attr(rydshift, rydshift_tool::apple(function = "NSTemporaryDirectory()"))]
    //~^ ERROR rydshift: `NSTemporaryDirectory()` is not a function of a module: `Module.name(..)`
    pub fn directory(&self) {
        match self.absent {}
    }

    #[cfg_attr(rydshift, rydshift_tool::apple(method = "insetBy(dx:dy:)", module = "Core-Graphics"))]
    //~^ ERROR rydshift: `Core-Graphics` is not a Swift module
    pub fn inset(&self) {
        match self.absent {}
    }

    #[cfg_attr(rydshift, rydshift_tool::apple(method = "perform(_:)", callback = "later"))]
    //~^ ERROR rydshift: `later` is not when the platform calls a closure: `during`, `main` or `hopped`
    pub fn perform(&self) {
        match self.absent {}
    }

    #[cfg_attr(rydshift, rydshift_tool::apple(throws))]
    //~^ ERROR rydshift: a host binding names its operation
    pub fn unnamed(&self) {
        match self.absent {}
    }

    #[cfg_attr(rydshift, rydshift_tool::apple(property = "length", set, async))]
    //~^ ERROR rydshift: `async` is said of what Swift awaits: a call, or a property or a subscript read
    pub fn awaited_write(&self, length: i64) {
        let _ = length;
        match self.absent {}
    }
}

/// What Swift awaits gives what its one type parameter is.
#[cfg_attr(rydshift, rydshift_tool::apple(pending))]
pub struct Unparameterized {
    pub absent: Absent,
}

pub fn unparameterized(pending: Unparameterized) { //~ ERROR rydshift: a `pending` struct gives what its one type parameter is
    let _ = pending; //~ ERROR rydshift: a `pending` struct gives what its one type parameter is
}
