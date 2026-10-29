// Foundation, and `NSObject`, the class its classes descend from.
//
// Written by `tooling/apple/` from the symbol graphs of Xcode build 17F42's SDKs:
// `pixi run generate:apple` writes it again; never edit it.

impl NsUserActivity {
    /// `Foundation.NSUserActivity.deleteAllSavedUserActivities(completionHandler:)`.
    #[cfg_attr(
        rydshift,
        rydshift_tool::apple(
            static_method = "deleteAllSavedUserActivities(completionHandler:)",
            callback = "hopped"
        )
    )]
    pub fn delete_all_saved_user_activities(platform: Platform, handler: Box<dyn FnMut()>) {
        let _ = handler;
        platform.never()
    }

    /// `Foundation.NSUserActivity.isEligibleForPrediction`.
    #[cfg_attr(
        rydshift,
        rydshift_tool::apple(
            property = "isEligibleForPrediction",
            available = "iOS 18.0, macCatalyst 18.0"
        )
    )]
    pub fn is_eligible_for_prediction(&self) -> bool {
        match self.absent {}
    }

    /// Sets `Foundation.NSUserActivity.isEligibleForPrediction`.
    #[cfg_attr(
        rydshift,
        rydshift_tool::apple(
            property = "isEligibleForPrediction",
            set,
            available = "iOS 18.0, macCatalyst 18.0"
        )
    )]
    pub fn set_is_eligible_for_prediction(&self, value: bool) {
        let _ = value;
        match self.absent {}
    }
}

/// `any Foundation.NSUserActivityDelegate`.
#[cfg_attr(
    rydshift,
    rydshift_tool::apple(protocol = "Foundation.NSUserActivityDelegate")
)]
pub struct AnyNsUserActivityDelegate {
    pub(crate) absent: Absent,
}

impl Clone for AnyNsUserActivityDelegate {
    #[cfg_attr(rydshift, rydshift_tool::apple(identity))]
    fn clone(&self) -> Self {
        match self.absent {}
    }
}

impl AnyNsUserActivityDelegate {
    /// Whether `other` is the same object.
    #[cfg_attr(rydshift, rydshift_tool::apple(identical))]
    pub fn identical(&self, other: &AnyNsUserActivityDelegate) -> bool {
        let _ = other;
        match self.absent {}
    }
}

impl AnyNsUserActivityDelegate {
    /// An object that conforms to `Foundation.NSUserActivityDelegate` by `value`'s impl of `NsUserActivityDelegate`, holding `value` until
    /// the platform and Rust let go of it.
    #[cfg_attr(rydshift, rydshift_tool::apple(adapt))]
    pub fn new<T: NsUserActivityDelegate>(main: MainThread, value: T) -> AnyNsUserActivityDelegate {
        let _ = value;
        main.never()
    }
}

/// `Foundation.NSUserActivityDelegate`, which a type conforms to through an adapter: `AnyNsUserActivityDelegate::new`.
#[cfg_attr(
    rydshift,
    rydshift_tool::apple(adapter = "Foundation.NSUserActivityDelegate")
)]
pub trait NsUserActivityDelegate: Sized + 'static {}

/// `Foundation.NSUserAppleScriptTask`.
#[cfg_attr(
    rydshift,
    rydshift_tool::apple(class = "Foundation.NSUserAppleScriptTask", available = "macOS 15.0")
)]
pub struct NsUserAppleScriptTask {
    pub(crate) absent: Absent,
}

impl Clone for NsUserAppleScriptTask {
    #[cfg_attr(rydshift, rydshift_tool::apple(identity))]
    fn clone(&self) -> Self {
        match self.absent {}
    }
}

impl NsUserAppleScriptTask {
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

    /// The value, where `object` is a `Foundation.NSUserAppleScriptTask`.
    #[cfg_attr(rydshift, rydshift_tool::apple(downcast))]
    pub fn downcast(object: &NsObject) -> Option<NsUserAppleScriptTask> {
        let _ = object;
        None
    }

    /// Whether `other` is the same object.
    #[cfg_attr(rydshift, rydshift_tool::apple(identical))]
    pub fn identical(&self, other: &NsUserAppleScriptTask) -> bool {
        let _ = other;
        match self.absent {}
    }
}

impl NsUserAppleScriptTask {
    /// `Foundation.NSUserAppleScriptTask.init(url:)`.
    #[cfg_attr(
        rydshift,
        rydshift_tool::apple(init = "init(url:)", throws, available = "macOS 15.0")
    )]
    pub fn with_url(platform: Platform, url: &Url) -> Result<NsUserAppleScriptTask, Error> {
        let _ = url;
        platform.never()
    }

    /// `Foundation.NSUserAppleScriptTask.init()`.
    #[cfg_attr(
        rydshift,
        rydshift_tool::apple(init = "init()", available = "macOS 15.0")
    )]
    pub fn new(platform: Platform) -> NsUserAppleScriptTask {
        platform.never()
    }
}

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
