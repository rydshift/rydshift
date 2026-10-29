// Foundation, and `NSObject`, the class its classes descend from.
//
// Written by `tooling/apple/` from the symbol graphs of Xcode build 17F42's SDKs:
// `pixi run generate:apple` writes it again; never edit it.

/// `Foundation.NSUserAutomatorTask`.
#[cfg_attr(
    rydshift,
    rydshift_tool::apple(class = "Foundation.NSUserAutomatorTask", available = "macOS 15.0")
)]
pub struct NsUserAutomatorTask {
    pub(crate) absent: Absent,
}

impl Clone for NsUserAutomatorTask {
    #[cfg_attr(rydshift, rydshift_tool::apple(identity))]
    fn clone(&self) -> Self {
        match self.absent {}
    }
}

impl NsUserAutomatorTask {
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

    /// The value, where `object` is a `Foundation.NSUserAutomatorTask`.
    #[cfg_attr(rydshift, rydshift_tool::apple(downcast))]
    pub fn downcast(object: &NsObject) -> Option<NsUserAutomatorTask> {
        let _ = object;
        None
    }

    /// Whether `other` is the same object.
    #[cfg_attr(rydshift, rydshift_tool::apple(identical))]
    pub fn identical(&self, other: &NsUserAutomatorTask) -> bool {
        let _ = other;
        match self.absent {}
    }
}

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

/// `any Foundation.NSUserNotificationCenterDelegate`.
#[cfg_attr(
    rydshift,
    rydshift_tool::apple(
        protocol = "Foundation.NSUserNotificationCenterDelegate",
        available = "macOS 15.0, macCatalyst 18.0"
    )
)]
pub struct AnyNsUserNotificationCenterDelegate {
    pub(crate) absent: Absent,
}

impl Clone for AnyNsUserNotificationCenterDelegate {
    #[cfg_attr(rydshift, rydshift_tool::apple(identity))]
    fn clone(&self) -> Self {
        match self.absent {}
    }
}

impl AnyNsUserNotificationCenterDelegate {
    /// Whether `other` is the same object.
    #[cfg_attr(rydshift, rydshift_tool::apple(identical))]
    pub fn identical(&self, other: &AnyNsUserNotificationCenterDelegate) -> bool {
        let _ = other;
        match self.absent {}
    }
}

impl AnyNsUserNotificationCenterDelegate {
    /// An object that conforms to `Foundation.NSUserNotificationCenterDelegate` by `value`'s impl of `NsUserNotificationCenterDelegate`, holding `value` until
    /// the platform and Rust let go of it.
    #[cfg_attr(rydshift, rydshift_tool::apple(adapt))]
    pub fn new<T: NsUserNotificationCenterDelegate>(
        main: MainThread,
        value: T,
    ) -> AnyNsUserNotificationCenterDelegate {
        let _ = value;
        main.never()
    }
}

/// `Foundation.NSUserNotificationCenterDelegate`, which a type conforms to through an adapter: `AnyNsUserNotificationCenterDelegate::new`.
#[cfg_attr(
    rydshift,
    rydshift_tool::apple(adapter = "Foundation.NSUserNotificationCenterDelegate")
)]
pub trait NsUserNotificationCenterDelegate: Sized + 'static {}

/// `Foundation.NSUserScriptTask`.
#[cfg_attr(
    rydshift,
    rydshift_tool::apple(class = "Foundation.NSUserScriptTask", available = "macOS 15.0")
)]
pub struct NsUserScriptTask {
    pub(crate) absent: Absent,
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
