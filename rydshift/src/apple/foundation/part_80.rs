// Foundation, and `NSObject`, the class its classes descend from.
//
// Written by `tooling/apple/` from the symbol graphs of Xcode build 17F42's SDKs:
// `pixi run generate:apple` writes it again; never edit it.

impl NsUserActivity {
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

    /// `Foundation.NSUserActivity.deleteSavedUserActivities(withPersistentIdentifiers:)`.
    #[cfg_attr(
        rydshift,
        rydshift_tool::apple(
            static_method = "deleteSavedUserActivities(withPersistentIdentifiers:)",
            async
        )
    )]
    pub fn delete_saved_user_activities(
        platform: Platform,
        persistent_identifiers: &[&str],
    ) -> Pending<()> {
        let _ = persistent_identifiers;
        platform.never()
    }
}

impl NsUserActivity {
    /// `Foundation.NSUserActivity.deleteAllSavedUserActivities()`.
    #[cfg_attr(
        rydshift,
        rydshift_tool::apple(static_method = "deleteAllSavedUserActivities()", async)
    )]
    pub fn delete_all_saved_user_activities(platform: Platform) -> Pending<()> {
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

/// `Foundation.NSValue`.
#[cfg_attr(rydshift, rydshift_tool::apple(class = "Foundation.NSValue"))]
pub struct NsValue {
    pub(crate) absent: Absent,
}

impl Clone for NsValue {
    #[cfg_attr(rydshift, rydshift_tool::apple(identity))]
    fn clone(&self) -> Self {
        match self.absent {}
    }
}

impl NsValue {
    /// The value as a `ObjectiveC.NSObject`, a class it descends from.
    #[cfg_attr(rydshift, rydshift_tool::apple(upcast))]
    pub fn as_ns_object(&self) -> NsObject {
        match self.absent {}
    }

    /// The value, where `object` is a `Foundation.NSValue`.
    #[cfg_attr(rydshift, rydshift_tool::apple(downcast))]
    pub fn downcast(object: &NsObject) -> Option<NsValue> {
        let _ = object;
        None
    }

    /// Whether `other` is the same object.
    #[cfg_attr(rydshift, rydshift_tool::apple(identical))]
    pub fn identical(&self, other: &NsValue) -> bool {
        let _ = other;
        match self.absent {}
    }
}
