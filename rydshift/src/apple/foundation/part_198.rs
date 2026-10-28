// Foundation, and `NSObject`, the class its classes descend from.
//
// Written by `tooling/apple/` from the symbol graphs of Xcode build 17F42's SDKs:
// `pixi run generate:apple` writes it again; never edit it.

impl NsUserActivity {
    /// Sets `Foundation.NSUserActivity.isEligibleForHandoff`.
    #[cfg_attr(rydshift, rydshift_tool::apple(property = "isEligibleForHandoff", set))]
    pub fn set_is_eligible_for_handoff(&self, value: bool) {
        let _ = value;
        match self.absent {}
    }

    /// `Foundation.NSUserActivity.isEligibleForSearch`.
    #[cfg_attr(rydshift, rydshift_tool::apple(property = "isEligibleForSearch"))]
    pub fn is_eligible_for_search(&self) -> bool {
        match self.absent {}
    }

    /// Sets `Foundation.NSUserActivity.isEligibleForSearch`.
    #[cfg_attr(rydshift, rydshift_tool::apple(property = "isEligibleForSearch", set))]
    pub fn set_is_eligible_for_search(&self, value: bool) {
        let _ = value;
        match self.absent {}
    }

    /// `Foundation.NSUserActivity.isEligibleForPublicIndexing`.
    #[cfg_attr(
        rydshift,
        rydshift_tool::apple(property = "isEligibleForPublicIndexing")
    )]
    pub fn is_eligible_for_public_indexing(&self) -> bool {
        match self.absent {}
    }

    /// Sets `Foundation.NSUserActivity.isEligibleForPublicIndexing`.
    #[cfg_attr(
        rydshift,
        rydshift_tool::apple(property = "isEligibleForPublicIndexing", set)
    )]
    pub fn set_is_eligible_for_public_indexing(&self, value: bool) {
        let _ = value;
        match self.absent {}
    }

    /// `Foundation.NSUserActivity.persistentIdentifier`.
    #[cfg_attr(rydshift, rydshift_tool::apple(property = "persistentIdentifier"))]
    pub fn persistent_identifier(&self) -> Option<String> {
        match self.absent {}
    }

    /// Sets `Foundation.NSUserActivity.persistentIdentifier`.
    #[cfg_attr(rydshift, rydshift_tool::apple(property = "persistentIdentifier", set))]
    pub fn set_persistent_identifier(&self, value: Option<&str>) {
        let _ = value;
        match self.absent {}
    }

    /// `Foundation.NSUserActivity.deleteSavedUserActivities(withPersistentIdentifiers:completionHandler:)`.
    #[cfg_attr(
        rydshift,
        rydshift_tool::apple(
            static_method = "deleteSavedUserActivities(withPersistentIdentifiers:completionHandler:)",
            callback = "hopped"
        )
    )]
    pub fn delete_saved_user_activities(
        platform: Platform,
        persistent_identifiers: &[&str],
        handler: Box<dyn FnMut()>,
    ) {
        let _ = (persistent_identifiers, handler);
        platform.never()
    }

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
}

impl NsUserActivity {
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

/// `Foundation.NSUserAppleScriptTask`.
#[cfg_attr(
    rydshift,
    rydshift_tool::apple(class = "Foundation.NSUserAppleScriptTask", available = "macOS 15.0")
)]
pub struct NsUserAppleScriptTask {
    absent: Absent,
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
    absent: Absent,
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
