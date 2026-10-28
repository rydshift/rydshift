// UIKit, the interface of iOS and Mac Catalyst.
//
// Written by `tooling/apple/` from the symbol graphs of Xcode build 17F42's SDKs:
// `pixi run generate:apple` writes it again; never edit it.

impl UiDocument {
    /// `UIKit.UIDocument.enableEditing()`.
    #[cfg_attr(rydshift, rydshift_tool::apple(method = "enableEditing()"))]
    pub fn enable_editing(&self) {
        match self.absent {}
    }

    /// `UIKit.UIDocument.undoManager`.
    #[cfg_attr(rydshift, rydshift_tool::apple(property = "undoManager"))]
    pub fn undo_manager(&self) -> Option<UndoManager> {
        match self.absent {}
    }

    /// Sets `UIKit.UIDocument.undoManager`.
    #[cfg_attr(rydshift, rydshift_tool::apple(property = "undoManager", set))]
    pub fn set_undo_manager(&self, value: Option<&UndoManager>) {
        let _ = value;
        match self.absent {}
    }

    /// `UIKit.UIDocument.hasUnsavedChanges`.
    #[cfg_attr(rydshift, rydshift_tool::apple(property = "hasUnsavedChanges"))]
    pub fn has_unsaved_changes(&self) -> bool {
        match self.absent {}
    }

    /// `UIKit.UIDocument.updateChangeCount(_:)`.
    #[cfg_attr(rydshift, rydshift_tool::apple(method = "updateChangeCount(_:)"))]
    pub fn update_change_count(&self, change: UiDocumentChangeKind) {
        let _ = change;
        match self.absent {}
    }

    /// `UIKit.UIDocument.updateChangeCount(withToken:for:)`.
    #[cfg_attr(
        rydshift,
        rydshift_tool::apple(method = "updateChangeCount(withToken:for:)")
    )]
    pub fn update_change_count_with_token_for(
        &self,
        change_count_token: &NsObject,
        save_operation: UiDocumentSaveOperation,
    ) {
        let _ = (change_count_token, save_operation);
        match self.absent {}
    }

    /// `UIKit.UIDocument.savingFileType`.
    #[cfg_attr(rydshift, rydshift_tool::apple(property = "savingFileType"))]
    pub fn saving_file_type(&self) -> Option<String> {
        match self.absent {}
    }

    /// `UIKit.UIDocument.fileNameExtension(forType:saveOperation:)`.
    #[cfg_attr(
        rydshift,
        rydshift_tool::apple(method = "fileNameExtension(forType:saveOperation:)")
    )]
    pub fn file_name_extension(
        &self,
        type_name: Option<&str>,
        save_operation: UiDocumentSaveOperation,
    ) -> String {
        let _ = (type_name, save_operation);
        match self.absent {}
    }

    /// `UIKit.UIDocument.writeContents(_:to:for:originalContentsURL:)`.
    #[cfg_attr(
        rydshift,
        rydshift_tool::apple(method = "writeContents(_:to:for:originalContentsURL:)", throws)
    )]
    pub fn write_contents(
        &self,
        contents: &NsObject,
        url: &Url,
        save_operation: UiDocumentSaveOperation,
        original_contents_url: Option<&Url>,
    ) -> Result<(), Error> {
        let _ = (contents, url, save_operation, original_contents_url);
        match self.absent {}
    }

    /// `UIKit.UIDocument.read(from:)`.
    #[cfg_attr(rydshift, rydshift_tool::apple(method = "read(from:)", throws))]
    pub fn read(&self, url: &Url) -> Result<(), Error> {
        let _ = url;
        match self.absent {}
    }
}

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
