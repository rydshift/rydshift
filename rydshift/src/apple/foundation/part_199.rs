// Foundation, and `NSObject`, the class its classes descend from.
//
// Written by `tooling/apple/` from the symbol graphs of Xcode build 17F42's SDKs:
// `pixi run generate:apple` writes it again; never edit it.

impl NsUserAutomatorTask {
    /// `Foundation.NSUserAutomatorTask.init(url:)`.
    #[cfg_attr(
        rydshift,
        rydshift_tool::apple(init = "init(url:)", throws, available = "macOS 15.0")
    )]
    pub fn with_url(platform: Platform, url: &Url) -> Result<NsUserAutomatorTask, Error> {
        let _ = url;
        platform.never()
    }

    /// `Foundation.NSUserAutomatorTask.init()`.
    #[cfg_attr(
        rydshift,
        rydshift_tool::apple(init = "init()", available = "macOS 15.0")
    )]
    pub fn new(platform: Platform) -> NsUserAutomatorTask {
        platform.never()
    }
}

/// `Foundation.NSUserScriptTask`.
#[cfg_attr(
    rydshift,
    rydshift_tool::apple(class = "Foundation.NSUserScriptTask", available = "macOS 15.0")
)]
pub struct NsUserScriptTask {
    absent: Absent,
}

impl Clone for NsUserScriptTask {
    #[cfg_attr(rydshift, rydshift_tool::apple(identity))]
    fn clone(&self) -> Self {
        match self.absent {}
    }
}

impl NsUserScriptTask {
    /// The value as a `ObjectiveC.NSObject`, a class it descends from.
    #[cfg_attr(rydshift, rydshift_tool::apple(upcast))]
    pub fn as_ns_object(&self) -> NsObject {
        match self.absent {}
    }

    /// The value, where `object` is a `Foundation.NSUserScriptTask`.
    #[cfg_attr(rydshift, rydshift_tool::apple(downcast))]
    pub fn downcast(object: &NsObject) -> Option<NsUserScriptTask> {
        let _ = object;
        None
    }

    /// Whether `other` is the same object.
    #[cfg_attr(rydshift, rydshift_tool::apple(identical))]
    pub fn identical(&self, other: &NsUserScriptTask) -> bool {
        let _ = other;
        match self.absent {}
    }
}

impl NsUserScriptTask {
    /// `Foundation.NSUserScriptTask.init(url:)`.
    #[cfg_attr(
        rydshift,
        rydshift_tool::apple(init = "init(url:)", throws, available = "macOS 15.0")
    )]
    pub fn with_url(platform: Platform, url: &Url) -> Result<NsUserScriptTask, Error> {
        let _ = url;
        platform.never()
    }

    /// `Foundation.NSUserScriptTask.scriptURL`.
    #[cfg_attr(
        rydshift,
        rydshift_tool::apple(property = "scriptURL", available = "macOS 15.0")
    )]
    pub fn script_url(&self) -> Url {
        match self.absent {}
    }

    /// `Foundation.NSUserScriptTask.init()`.
    #[cfg_attr(
        rydshift,
        rydshift_tool::apple(init = "init()", available = "macOS 15.0")
    )]
    pub fn new(platform: Platform) -> NsUserScriptTask {
        platform.never()
    }
}

/// `Foundation.NSUserUnixTask`.
#[cfg_attr(
    rydshift,
    rydshift_tool::apple(class = "Foundation.NSUserUnixTask", available = "macOS 15.0")
)]
pub struct NsUserUnixTask {
    absent: Absent,
}

impl Clone for NsUserUnixTask {
    #[cfg_attr(rydshift, rydshift_tool::apple(identity))]
    fn clone(&self) -> Self {
        match self.absent {}
    }
}

impl NsUserUnixTask {
    /// The value as a `Foundation.NSUserScriptTask`, a class it descends from.
    #[cfg_attr(rydshift, rydshift_tool::apple(upcast))]
    pub fn as_ns_user_script_task(&self) -> NsUserScriptTask {
        match self.absent {}
    }

    /// The value as a `ObjectiveC.NSObject`, a class it descends from.
    #[cfg_attr(rydshift, rydshift_tool::apple(upcast))]
    pub fn as_ns_object(&self) -> NsObject {
        match self.absent {}
    }

    /// The value, where `object` is a `Foundation.NSUserUnixTask`.
    #[cfg_attr(rydshift, rydshift_tool::apple(downcast))]
    pub fn downcast(object: &NsObject) -> Option<NsUserUnixTask> {
        let _ = object;
        None
    }

    /// Whether `other` is the same object.
    #[cfg_attr(rydshift, rydshift_tool::apple(identical))]
    pub fn identical(&self, other: &NsUserUnixTask) -> bool {
        let _ = other;
        match self.absent {}
    }
}

impl NsUserUnixTask {
    /// `Foundation.NSUserUnixTask.standardInput`.
    #[cfg_attr(
        rydshift,
        rydshift_tool::apple(property = "standardInput", available = "macOS 15.0")
    )]
    pub fn standard_input(&self) -> Option<FileHandle> {
        match self.absent {}
    }

    /// Sets `Foundation.NSUserUnixTask.standardInput`.
    #[cfg_attr(
        rydshift,
        rydshift_tool::apple(property = "standardInput", set, available = "macOS 15.0")
    )]
    pub fn set_standard_input(&self, value: Option<&FileHandle>) {
        let _ = value;
        match self.absent {}
    }

    /// `Foundation.NSUserUnixTask.standardOutput`.
    #[cfg_attr(
        rydshift,
        rydshift_tool::apple(property = "standardOutput", available = "macOS 15.0")
    )]
    pub fn standard_output(&self) -> Option<FileHandle> {
        match self.absent {}
    }

    /// Sets `Foundation.NSUserUnixTask.standardOutput`.
    #[cfg_attr(
        rydshift,
        rydshift_tool::apple(property = "standardOutput", set, available = "macOS 15.0")
    )]
    pub fn set_standard_output(&self, value: Option<&FileHandle>) {
        let _ = value;
        match self.absent {}
    }

    /// `Foundation.NSUserUnixTask.standardError`.
    #[cfg_attr(
        rydshift,
        rydshift_tool::apple(property = "standardError", available = "macOS 15.0")
    )]
    pub fn standard_error(&self) -> Option<FileHandle> {
        match self.absent {}
    }

    /// Sets `Foundation.NSUserUnixTask.standardError`.
    #[cfg_attr(
        rydshift,
        rydshift_tool::apple(property = "standardError", set, available = "macOS 15.0")
    )]
    pub fn set_standard_error(&self, value: Option<&FileHandle>) {
        let _ = value;
        match self.absent {}
    }

    /// `Foundation.NSUserUnixTask.init(url:)`.
    #[cfg_attr(
        rydshift,
        rydshift_tool::apple(init = "init(url:)", throws, available = "macOS 15.0")
    )]
    pub fn with_url(platform: Platform, url: &Url) -> Result<NsUserUnixTask, Error> {
        let _ = url;
        platform.never()
    }

    /// `Foundation.NSUserUnixTask.init()`.
    #[cfg_attr(
        rydshift,
        rydshift_tool::apple(init = "init()", available = "macOS 15.0")
    )]
    pub fn new(platform: Platform) -> NsUserUnixTask {
        platform.never()
    }
}
