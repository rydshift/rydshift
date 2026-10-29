// Foundation, and `NSObject`, the class its classes descend from.
//
// Written by `tooling/apple/` from the symbol graphs of Xcode build 17F42's SDKs:
// `pixi run generate:apple` writes it again; never edit it.

impl NsUbiquitousKeyValueStore {
    /// `Foundation.NSUbiquitousKeyValueStore.set(_:forKey:)`.
    #[cfg_attr(rydshift, rydshift_tool::apple(method = "set(_:forKey:)"))]
    pub fn set_for_key_f64(&self, value: f64, a_key: &str) {
        let _ = (value, a_key);
        match self.absent {}
    }

    /// `Foundation.NSUbiquitousKeyValueStore.set(_:forKey:)`.
    #[cfg_attr(rydshift, rydshift_tool::apple(method = "set(_:forKey:)"))]
    pub fn set_for_key_bool(&self, value: bool, a_key: &str) {
        let _ = (value, a_key);
        match self.absent {}
    }

    /// `Foundation.NSUbiquitousKeyValueStore.synchronize()`.
    #[cfg_attr(rydshift, rydshift_tool::apple(method = "synchronize()"))]
    pub fn synchronize(&self) -> bool {
        match self.absent {}
    }

    /// `Foundation.NSUbiquitousKeyValueStore.didChangeExternallyNotification`.
    #[cfg_attr(
        rydshift,
        rydshift_tool::apple(static_property = "didChangeExternallyNotification")
    )]
    pub fn did_change_externally_notification(platform: Platform) -> NsNotificationName {
        platform.never()
    }

    /// `Foundation.NSUbiquitousKeyValueStore.init()`.
    #[cfg_attr(rydshift, rydshift_tool::apple(init = "init()"))]
    pub fn new(platform: Platform) -> NsUbiquitousKeyValueStore {
        platform.never()
    }
}

/// `Foundation.NSUserActivity`.
#[cfg_attr(rydshift, rydshift_tool::apple(class = "Foundation.NSUserActivity"))]
pub struct NsUserActivity {
    pub(crate) absent: Absent,
}

impl Clone for NsUserActivity {
    #[cfg_attr(rydshift, rydshift_tool::apple(identity))]
    fn clone(&self) -> Self {
        match self.absent {}
    }
}

impl NsUserActivity {
    /// The value as a `ObjectiveC.NSObject`, a class it descends from.
    #[cfg_attr(rydshift, rydshift_tool::apple(upcast))]
    pub fn as_ns_object(&self) -> NsObject {
        match self.absent {}
    }

    /// The value, where `object` is a `Foundation.NSUserActivity`.
    #[cfg_attr(rydshift, rydshift_tool::apple(downcast))]
    pub fn downcast(object: &NsObject) -> Option<NsUserActivity> {
        let _ = object;
        None
    }

    /// Whether `other` is the same object.
    #[cfg_attr(rydshift, rydshift_tool::apple(identical))]
    pub fn identical(&self, other: &NsUserActivity) -> bool {
        let _ = other;
        match self.absent {}
    }
}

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

    /// `Foundation.NSUserActivity.delegate`.
    #[cfg_attr(rydshift, rydshift_tool::apple(property = "delegate"))]
    pub fn delegate(&self) -> Option<AnyNsUserActivityDelegate> {
        match self.absent {}
    }

    /// Sets `Foundation.NSUserActivity.delegate`.
    #[cfg_attr(rydshift, rydshift_tool::apple(property = "delegate", set))]
    pub fn set_delegate(&self, value: Option<&AnyNsUserActivityDelegate>) {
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
}
