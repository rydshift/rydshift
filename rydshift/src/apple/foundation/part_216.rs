// Foundation, and `NSObject`, the class its classes descend from.
//
// Written by `tooling/apple/` from the symbol graphs of Xcode build 17F42's SDKs:
// `pixi run generate:apple` writes it again; never edit it.

impl NsUserActivity {
    /// `Foundation.NSUserActivity.expirationDate`.
    #[cfg_attr(rydshift, rydshift_tool::apple(property = "expirationDate"))]
    pub fn expiration_date(&self) -> Option<Date> {
        match self.absent {}
    }

    /// Sets `Foundation.NSUserActivity.expirationDate`.
    #[cfg_attr(rydshift, rydshift_tool::apple(property = "expirationDate", set))]
    pub fn set_expiration_date(&self, value: Option<&Date>) {
        let _ = value;
        match self.absent {}
    }

    /// `Foundation.NSUserActivity.supportsContinuationStreams`.
    #[cfg_attr(
        rydshift,
        rydshift_tool::apple(property = "supportsContinuationStreams")
    )]
    pub fn supports_continuation_streams(&self) -> bool {
        match self.absent {}
    }

    /// Sets `Foundation.NSUserActivity.supportsContinuationStreams`.
    #[cfg_attr(
        rydshift,
        rydshift_tool::apple(property = "supportsContinuationStreams", set)
    )]
    pub fn set_supports_continuation_streams(&self, value: bool) {
        let _ = value;
        match self.absent {}
    }

    /// `Foundation.NSUserActivity.targetContentIdentifier`.
    #[cfg_attr(rydshift, rydshift_tool::apple(property = "targetContentIdentifier"))]
    pub fn target_content_identifier(&self) -> Option<String> {
        match self.absent {}
    }

    /// Sets `Foundation.NSUserActivity.targetContentIdentifier`.
    #[cfg_attr(
        rydshift,
        rydshift_tool::apple(property = "targetContentIdentifier", set)
    )]
    pub fn set_target_content_identifier(&self, value: Option<&str>) {
        let _ = value;
        match self.absent {}
    }

    /// `Foundation.NSUserActivity.becomeCurrent()`.
    #[cfg_attr(rydshift, rydshift_tool::apple(method = "becomeCurrent()"))]
    pub fn become_current(&self) {
        match self.absent {}
    }

    /// `Foundation.NSUserActivity.resignCurrent()`.
    #[cfg_attr(rydshift, rydshift_tool::apple(method = "resignCurrent()"))]
    pub fn resign_current(&self) {
        match self.absent {}
    }

    /// `Foundation.NSUserActivity.invalidate()`.
    #[cfg_attr(rydshift, rydshift_tool::apple(method = "invalidate()"))]
    pub fn invalidate(&self) {
        match self.absent {}
    }

    /// `Foundation.NSUserActivity.isEligibleForHandoff`.
    #[cfg_attr(rydshift, rydshift_tool::apple(property = "isEligibleForHandoff"))]
    pub fn is_eligible_for_handoff(&self) -> bool {
        match self.absent {}
    }
}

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
