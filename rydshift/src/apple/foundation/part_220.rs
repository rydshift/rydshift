// Foundation, and `NSObject`, the class its classes descend from.
//
// Written by `tooling/apple/` from the symbol graphs of Xcode build 17F42's SDKs:
// `pixi run generate:apple` writes it again; never edit it.

impl NsUserActivity {
    /// `Foundation.NSUserActivity.init(activityType:)`.
    #[cfg_attr(rydshift, rydshift_tool::apple(init = "init(activityType:)"))]
    pub fn with_activity_type(platform: Platform, activity_type: &str) -> NsUserActivity {
        let _ = activity_type;
        platform.never()
    }

    /// `Foundation.NSUserActivity.activityType`.
    #[cfg_attr(rydshift, rydshift_tool::apple(property = "activityType"))]
    pub fn activity_type(&self) -> String {
        match self.absent {}
    }

    /// `Foundation.NSUserActivity.title`.
    #[cfg_attr(rydshift, rydshift_tool::apple(property = "title"))]
    pub fn title(&self) -> Option<String> {
        match self.absent {}
    }

    /// Sets `Foundation.NSUserActivity.title`.
    #[cfg_attr(rydshift, rydshift_tool::apple(property = "title", set))]
    pub fn set_title(&self, value: Option<&str>) {
        let _ = value;
        match self.absent {}
    }

    /// `Foundation.NSUserActivity.needsSave`.
    #[cfg_attr(rydshift, rydshift_tool::apple(property = "needsSave"))]
    pub fn needs_save(&self) -> bool {
        match self.absent {}
    }

    /// Sets `Foundation.NSUserActivity.needsSave`.
    #[cfg_attr(rydshift, rydshift_tool::apple(property = "needsSave", set))]
    pub fn set_needs_save(&self, value: bool) {
        let _ = value;
        match self.absent {}
    }

    /// `Foundation.NSUserActivity.webpageURL`.
    #[cfg_attr(rydshift, rydshift_tool::apple(property = "webpageURL"))]
    pub fn webpage_url(&self) -> Option<Url> {
        match self.absent {}
    }

    /// Sets `Foundation.NSUserActivity.webpageURL`.
    #[cfg_attr(rydshift, rydshift_tool::apple(property = "webpageURL", set))]
    pub fn set_webpage_url(&self, value: Option<&Url>) {
        let _ = value;
        match self.absent {}
    }

    /// `Foundation.NSUserActivity.referrerURL`.
    #[cfg_attr(rydshift, rydshift_tool::apple(property = "referrerURL"))]
    pub fn referrer_url(&self) -> Option<Url> {
        match self.absent {}
    }

    /// Sets `Foundation.NSUserActivity.referrerURL`.
    #[cfg_attr(rydshift, rydshift_tool::apple(property = "referrerURL", set))]
    pub fn set_referrer_url(&self, value: Option<&Url>) {
        let _ = value;
        match self.absent {}
    }
}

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
