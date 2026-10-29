//@ backend: swift
// A binding whose operation, values or isolation do not fit what it says it is.

use std::marker::PhantomData;

pub enum Absent {}

#[cfg_attr(rydshift, rydshift_tool::apple(platform))]
pub struct Platform {
    absent: Absent,
}

#[cfg_attr(rydshift, rydshift_tool::apple(error))]
pub struct Error {
    absent: Absent,
}

#[cfg_attr(rydshift, rydshift_tool::apple(class = "Foundation.NSString"))]
pub struct Text {
    absent: Absent,
}

#[cfg_attr(rydshift, rydshift_tool::apple(structure = "Foundation.URL"))]
pub struct Url {
    pub absent: Absent,
}

/// Held by the thread that made it.
#[cfg_attr(rydshift, rydshift_tool::apple(class = "Foundation.UndoManager", main_actor))]
pub struct Undo {
    absent: Absent,
    local: PhantomData<*const ()>,
}

/// Of the main actor, and `Send`.
#[cfg_attr(rydshift, rydshift_tool::apple(class = "Foundation.UndoManager", main_actor))]
pub struct Shared {
    absent: Absent,
}

#[cfg_attr(rydshift, rydshift_tool::apple(raw = "Foundation.NSString.CompareOptions", options))]
pub struct Named(pub String);

#[cfg_attr(rydshift, rydshift_tool::apple(cases = "Foundation.ComparisonResult"))]
pub enum Order {
    #[cfg_attr(rydshift, rydshift_tool::apple(case = "orderedSame"))]
    Same,
    Other,
    //~^ ERROR rydshift: a variant of cases holds nothing and names its case
}

#[cfg_attr(rydshift, rydshift_tool::apple(record = "Foundation.NSRange"))]
pub struct Range {
    #[cfg_attr(rydshift, rydshift_tool::apple(member = "location"))]
    pub location: isize,
    pub length: isize,
    //~^ ERROR rydshift: a field of a record names its member
}

pub struct Plain;

impl Plain {
    #[cfg_attr(rydshift, rydshift_tool::apple(method = "describe()"))]
    pub fn describe(&self) -> String {
    //~^ ERROR rydshift: `Plain` is not an Apple type, which this binding is on
        String::new()
    }

    #[cfg_attr(rydshift, rydshift_tool::apple(init = "init()"))]
    pub fn new(platform: Platform) -> Plain {
    //~^ ERROR rydshift: an initializer, a static method or a static property is in an impl of the Apple type it belongs to
        let _ = platform;
        Plain
    }
}

impl Text {
    #[cfg_attr(rydshift, rydshift_tool::apple(method = "components(separatedBy:)"))]
    pub fn components(&self, separator: &str, limit: usize) -> Vec<String> {
    //~^ ERROR rydshift: this host binding does not take the parameters its operation does
        let _ = (separator, limit);
        match self.absent {}
    }

    #[cfg_attr(rydshift, rydshift_tool::apple(property = "description"))]
    pub fn description(&self) -> &str {
    //~^ ERROR rydshift: an Apple binding gives `&str`, a borrow: what Swift gives is copied, and given as a value
        match self.absent {}
    }

    #[cfg_attr(rydshift, rydshift_tool::apple(downcast))]
    pub fn as_url(&self) -> Text {
    //~^ ERROR rydshift: a downcast gives `Option` of the class
        match self.absent {}
    }

    #[cfg_attr(rydshift, rydshift_tool::apple(upcast))]
    pub fn as_structure(&self) -> Url {
    //~^ ERROR rydshift: `Url` is not a class, which a cast gives
        match self.absent {}
    }

    #[cfg_attr(rydshift, rydshift_tool::apple(init = "init(contentsOfFile:)", throws))]
    pub fn read(platform: Platform, path: &str) -> Option<Text> {
    //~^ ERROR rydshift: an Apple binding that throws gives `Result<T, Error>`, `Error` what it throws
        let _ = (platform, path);
        None
    }

    #[cfg_attr(rydshift, rydshift_tool::apple(method = "compare(_:options:)"))]
    pub fn compare(&self, other: &str, options: Named) -> Order {
    //~^ ERROR rydshift: `Named` holds a raw value, and is a struct of one integer
        let _ = (other, options);
        match self.absent {}
    }

    #[cfg_attr(rydshift, rydshift_tool::apple(method = "compare(_:)"))]
    pub fn order(&self, other: &str) -> Order {
        let _ = other;
        match self.absent {}
    }

    #[cfg_attr(rydshift, rydshift_tool::apple(method = "range(of:)"))]
    pub fn range(&self, searched: &str) -> Range {
        let _ = searched;
        match self.absent {}
    }

    #[cfg_attr(rydshift, rydshift_tool::apple(method = "character(at:)"))]
    pub fn character(&self, index: usize) -> char {
    //~^ ERROR rydshift: a value of `char` does not cross to the platform
        let _ = index;
        match self.absent {}
    }
}

impl Undo {
    #[cfg_attr(rydshift, rydshift_tool::apple(init = "init()"))]
    pub fn new(platform: Platform) -> Undo {
    //~^ ERROR rydshift: `Undo::new` runs on the main actor, and takes `MainThread`
        let _ = platform;
        match platform.absent {}
    }

    #[cfg_attr(rydshift, rydshift_tool::apple(property = "canUndo"))]
    pub fn can_undo(&self) -> bool {
        let _ = self.local;
        match self.absent {}
    }
}

impl Shared {
//~^ ERROR rydshift: `Foundation.UndoManager` is of the main actor, which no other thread may hold, and `Shared` is `Send`
    #[cfg_attr(rydshift, rydshift_tool::apple(property = "canUndo"))]
    pub fn can_undo(&self) -> bool {
    //~^ ERROR rydshift: `Foundation.UndoManager` is of the main actor, which no other thread may hold, and `Shared` is `Send`
        match self.absent {}
    }
}

impl Error {
    #[cfg_attr(rydshift, rydshift_tool::apple(property = "localizedDescription"))]
    pub fn describe(&self) -> String {
        match self.absent {}
    }
}

#[cfg_attr(rydshift, rydshift_tool::apple(token, available = "macOS 26.0, iOS 26.0, macCatalyst 26.0"))]
pub struct Since26 {
    pub absent: Absent,
}

impl Since26 {
    #[cfg_attr(rydshift, rydshift_tool::apple(detect_available))]
    pub fn detect() -> bool {
    //~^ ERROR rydshift: a detection gives `Option` of the token it detects
        false
    }
}

impl Text {
    #[cfg_attr(rydshift, rydshift_tool::apple(property = "isRepeatedDay", available = "macOS 26.0, iOS 26.0, macCatalyst 26.0"))]
    pub fn repeated(&self) -> bool {
    //~^ ERROR rydshift: `Text::repeated` is newer than the oldest version the runtime supports, and takes a token of where it is
        match self.absent {}
    }

    #[cfg_attr(rydshift, rydshift_tool::apple(property = "isRepeatedDay", available = "macOS 26.0, iOS 26.0, macCatalyst 26.0"))]
    pub fn proved(&self, since: Since26) -> bool {
        let _ = since;
        match self.absent {}
    }
}

/// Closures the platform calls, each said wrong.
#[cfg_attr(rydshift, rydshift_tool::apple(class = "Foundation.RunLoop"))]
pub struct Looping {
    absent: Absent,
}

impl Looping {
    #[cfg_attr(rydshift, rydshift_tool::apple(method = "perform(_:)"))]
    pub fn unsaid(&self, block: Box<dyn FnMut()>) {
    //~^ ERROR rydshift: a binding that takes a closure says when the platform calls it
        let _ = block;
        match self.absent {}
    }

    #[cfg_attr(rydshift, rydshift_tool::apple(method = "cancel()", callback = "hopped"))]
    pub fn closureless(&self) {
    //~^ ERROR rydshift: `callback` is said of a binding that takes a closure
        match self.absent {}
    }

    #[cfg_attr(rydshift, rydshift_tool::apple(method = "perform(_:)", callback = "hopped"))]
    pub fn borrowed(&self, block: Box<dyn FnMut(&str)>) {
    //~^ ERROR rydshift: a closure the platform calls takes what it is handed by value, and not `&str`
        let _ = block;
        match self.absent {}
    }

    #[cfg_attr(rydshift, rydshift_tool::apple(method = "perform(_:)", callback = "hopped"))]
    pub fn sent_class(&self, block: Box<dyn FnMut(Text)>) {
    //~^ ERROR rydshift: a closure the platform calls on another thread takes only what Swift can send there, and not `Text`, a class's
        let _ = block;
        match self.absent {}
    }

    #[cfg_attr(rydshift, rydshift_tool::apple(method = "perform(_:)", callback = "hopped"))]
    pub fn sent_back(&self, block: Box<dyn FnMut() -> bool>) {
    //~^ ERROR rydshift: a closure the platform calls on another thread gives nothing back, and not `bool`
        let _ = block;
        match self.absent {}
    }

    #[cfg_attr(rydshift, rydshift_tool::apple(method = "perform(_:)", callback = "main"))]
    pub fn later(&self, block: Box<dyn FnMut()>) {
    //~^ ERROR rydshift: a binding whose closure the platform calls later where it was called runs on the main actor
        let _ = block;
        match self.absent {}
    }

    #[cfg_attr(rydshift, rydshift_tool::apple(method = "load()", async))]
    pub fn load(&self) -> String {
    //~^ ERROR rydshift: a binding Swift awaits gives `Pending` of what the operation gives
        match self.absent {}
    }

    #[cfg_attr(rydshift, rydshift_tool::apple(method = "perform(_:)", async, callback = "during"))]
    pub fn awaited_during(&self, block: Box<dyn FnMut()>) -> Pending<()> {
    //~^ ERROR rydshift: a binding Swift awaits calls its closure later, on the main thread: `callback = "main"`
        let _ = block;
        match self.absent {}
    }
}

/// What an operation Swift awaits gives.
#[cfg_attr(rydshift, rydshift_tool::apple(pending))]
pub struct Pending<T> {
    pub absent: Absent,
    pub gives: PhantomData<T>,
}
