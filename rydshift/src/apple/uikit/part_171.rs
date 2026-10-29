// UIKit, the interface of iOS and Mac Catalyst.
//
// Written by `tooling/apple/` from the symbol graphs of Xcode build 17F42's SDKs:
// `pixi run generate:apple` writes it again; never edit it.

impl UiDocument {
    /// `UIKit.UIDocument.userActivity`.
    #[cfg_attr(rydshift, rydshift_tool::apple(property = "userActivity"))]
    pub fn user_activity(&self) -> Option<NsUserActivity> {
        match self.absent {}
    }

    /// Sets `UIKit.UIDocument.userActivity`.
    #[cfg_attr(rydshift, rydshift_tool::apple(property = "userActivity", set))]
    pub fn set_user_activity(&self, value: Option<&NsUserActivity>) {
        let _ = value;
        match self.absent {}
    }

    /// `UIKit.UIDocument.updateUserActivityState(_:)`.
    #[cfg_attr(rydshift, rydshift_tool::apple(method = "updateUserActivityState(_:)"))]
    pub fn update_user_activity_state(&self, user_activity: &NsUserActivity) {
        let _ = user_activity;
        match self.absent {}
    }

    /// `UIKit.UIDocument.restoreUserActivityState(_:)`.
    #[cfg_attr(
        rydshift,
        rydshift_tool::apple(method = "restoreUserActivityState(_:)")
    )]
    pub fn restore_user_activity_state(&self, user_activity: &NsUserActivity) {
        let _ = user_activity;
        match self.absent {}
    }

    /// `UIKit.UIDocument.userActivityURLKey`.
    #[cfg_attr(rydshift, rydshift_tool::apple(static_property = "userActivityURLKey"))]
    pub fn user_activity_url_key(platform: Platform) -> String {
        platform.never()
    }

    /// `UIKit.UIDocument.stateChangedNotification`.
    #[cfg_attr(
        rydshift,
        rydshift_tool::apple(static_property = "stateChangedNotification")
    )]
    pub fn state_changed_notification(platform: Platform) -> NsNotificationName {
        platform.never()
    }

    /// `UIKit.UIDocument.didMoveToWritableLocationNotification`.
    #[cfg_attr(
        rydshift,
        rydshift_tool::apple(
            static_property = "didMoveToWritableLocationNotification",
            available = "iOS 26.0, macCatalyst 26.0"
        )
    )]
    pub fn did_move_to_writable_location_notification(
        platform: Platform,
        since: SinceIos26_0Catalyst26_0,
    ) -> NsNotificationName {
        let _ = since;
        platform.never()
    }

    /// `UIKit.UIDocument.didMoveToWritableLocationOldURLKey`.
    #[cfg_attr(
        rydshift,
        rydshift_tool::apple(
            static_property = "didMoveToWritableLocationOldURLKey",
            available = "iOS 26.0, macCatalyst 26.0"
        )
    )]
    pub fn did_move_to_writable_location_old_url_key(
        platform: Platform,
        since: SinceIos26_0Catalyst26_0,
    ) -> String {
        let _ = since;
        platform.never()
    }

    /// `UIKit.UIDocument.init()`.
    #[cfg_attr(rydshift, rydshift_tool::apple(init = "init()"))]
    pub fn new(platform: Platform) -> UiDocument {
        platform.never()
    }

    /// `UIKit.UIDocument.presentedItemURL`.
    #[cfg_attr(rydshift, rydshift_tool::apple(property = "presentedItemURL"))]
    pub fn presented_item_url(&self) -> Option<Url> {
        match self.absent {}
    }
}

impl UiDocument {
    /// `UIKit.UIDocument.presentedItemOperationQueue`.
    #[cfg_attr(
        rydshift,
        rydshift_tool::apple(property = "presentedItemOperationQueue")
    )]
    pub fn presented_item_operation_queue(&self) -> OperationQueue {
        match self.absent {}
    }

    /// `UIKit.UIDocument.presentedItemDidMove(to:)`.
    #[cfg_attr(rydshift, rydshift_tool::apple(method = "presentedItemDidMove(to:)"))]
    pub fn presented_item_did_move(&self, new_url: &Url) {
        let _ = new_url;
        match self.absent {}
    }

    /// `UIKit.UIDocument.presentedItemDidChange()`.
    #[cfg_attr(rydshift, rydshift_tool::apple(method = "presentedItemDidChange()"))]
    pub fn presented_item_did_change(&self) {
        match self.absent {}
    }

    /// `UIKit.UIDocument.presentedItemDidGain(_:)`.
    #[cfg_attr(rydshift, rydshift_tool::apple(method = "presentedItemDidGain(_:)"))]
    pub fn presented_item_did_gain(&self, version: &NsFileVersion) {
        let _ = version;
        match self.absent {}
    }

    /// `UIKit.UIDocument.presentedItemDidLose(_:)`.
    #[cfg_attr(rydshift, rydshift_tool::apple(method = "presentedItemDidLose(_:)"))]
    pub fn presented_item_did_lose(&self, version: &NsFileVersion) {
        let _ = version;
        match self.absent {}
    }

    /// `UIKit.UIDocument.presentedItemDidResolveConflict(_:)`.
    #[cfg_attr(
        rydshift,
        rydshift_tool::apple(method = "presentedItemDidResolveConflict(_:)")
    )]
    pub fn presented_item_did_resolve_conflict(&self, version: &NsFileVersion) {
        let _ = version;
        match self.absent {}
    }

    /// `UIKit.UIDocument.presentedSubitemDidAppear(at:)`.
    #[cfg_attr(
        rydshift,
        rydshift_tool::apple(method = "presentedSubitemDidAppear(at:)")
    )]
    pub fn presented_subitem_did_appear(&self, url: &Url) {
        let _ = url;
        match self.absent {}
    }

    /// `UIKit.UIDocument.presentedSubitem(at:didMoveTo:)`.
    #[cfg_attr(
        rydshift,
        rydshift_tool::apple(method = "presentedSubitem(at:didMoveTo:)")
    )]
    pub fn presented_subitem_at_did_move_to(&self, old_url: &Url, new_url: &Url) {
        let _ = (old_url, new_url);
        match self.absent {}
    }

    /// `UIKit.UIDocument.presentedSubitemDidChange(at:)`.
    #[cfg_attr(
        rydshift,
        rydshift_tool::apple(method = "presentedSubitemDidChange(at:)")
    )]
    pub fn presented_subitem_did_change(&self, url: &Url) {
        let _ = url;
        match self.absent {}
    }

    /// `UIKit.UIDocument.presentedSubitem(at:didGain:)`.
    #[cfg_attr(
        rydshift,
        rydshift_tool::apple(method = "presentedSubitem(at:didGain:)")
    )]
    pub fn presented_subitem_at_did_gain(&self, url: &Url, version: &NsFileVersion) {
        let _ = (url, version);
        match self.absent {}
    }
}

impl UiDocument {
    /// `UIKit.UIDocument.presentedSubitem(at:didLose:)`.
    #[cfg_attr(
        rydshift,
        rydshift_tool::apple(method = "presentedSubitem(at:didLose:)")
    )]
    pub fn presented_subitem_at_did_lose(&self, url: &Url, version: &NsFileVersion) {
        let _ = (url, version);
        match self.absent {}
    }

    /// `UIKit.UIDocument.presentedSubitem(at:didResolve:)`.
    #[cfg_attr(
        rydshift,
        rydshift_tool::apple(method = "presentedSubitem(at:didResolve:)")
    )]
    pub fn presented_subitem_at_did_resolve(&self, url: &Url, version: &NsFileVersion) {
        let _ = (url, version);
        match self.absent {}
    }
}

/// `UIKit.UIDocumentBrowserAction`.
#[cfg_attr(
    rydshift,
    rydshift_tool::apple(class = "UIKit.UIDocumentBrowserAction")
)]
pub struct UiDocumentBrowserAction {
    pub(crate) absent: Absent,
}

impl Clone for UiDocumentBrowserAction {
    #[cfg_attr(rydshift, rydshift_tool::apple(identity))]
    fn clone(&self) -> Self {
        match self.absent {}
    }
}

impl UiDocumentBrowserAction {
    /// The value as a `ObjectiveC.NSObject`, a class it descends from.
    #[cfg_attr(rydshift, rydshift_tool::apple(upcast))]
    pub fn as_ns_object(&self) -> NsObject {
        match self.absent {}
    }

    /// The value, where `object` is a `UIKit.UIDocumentBrowserAction`.
    #[cfg_attr(rydshift, rydshift_tool::apple(downcast))]
    pub fn downcast(object: &NsObject) -> Option<UiDocumentBrowserAction> {
        let _ = object;
        None
    }

    /// Whether `other` is the same object.
    #[cfg_attr(rydshift, rydshift_tool::apple(identical))]
    pub fn identical(&self, other: &UiDocumentBrowserAction) -> bool {
        let _ = other;
        match self.absent {}
    }
}
