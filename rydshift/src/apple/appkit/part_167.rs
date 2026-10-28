// AppKit, the Mac's interface.
//
// Written by `tooling/apple/` from the symbol graphs of Xcode build 17F42's SDKs:
// `pixi run generate:apple` writes it again; never edit it.

impl NsDocument {
    /// `AppKit.NSDocument.presentedItemDidChange()`.
    #[cfg_attr(rydshift, rydshift_tool::apple(method = "presentedItemDidChange()"))]
    pub fn presented_item_did_change(&self) {
        match self.absent {}
    }

    /// `AppKit.NSDocument.presentedItemDidGain(_:)`.
    #[cfg_attr(rydshift, rydshift_tool::apple(method = "presentedItemDidGain(_:)"))]
    pub fn presented_item_did_gain(&self, version: &NsFileVersion) {
        let _ = version;
        match self.absent {}
    }

    /// `AppKit.NSDocument.presentedItemDidLose(_:)`.
    #[cfg_attr(rydshift, rydshift_tool::apple(method = "presentedItemDidLose(_:)"))]
    pub fn presented_item_did_lose(&self, version: &NsFileVersion) {
        let _ = version;
        match self.absent {}
    }

    /// `AppKit.NSDocument.presentedItemDidResolveConflict(_:)`.
    #[cfg_attr(
        rydshift,
        rydshift_tool::apple(method = "presentedItemDidResolveConflict(_:)")
    )]
    pub fn presented_item_did_resolve_conflict(&self, version: &NsFileVersion) {
        let _ = version;
        match self.absent {}
    }

    /// `AppKit.NSDocument.encodeRestorableState(with:)`.
    #[cfg_attr(
        rydshift,
        rydshift_tool::apple(method = "encodeRestorableState(with:)")
    )]
    pub fn encode_restorable_state_with(&self, coder: &NsCoder) {
        let _ = coder;
        match self.absent {}
    }

    /// `AppKit.NSDocument.encodeRestorableState(with:backgroundQueue:)`.
    #[cfg_attr(
        rydshift,
        rydshift_tool::apple(method = "encodeRestorableState(with:backgroundQueue:)")
    )]
    pub fn encode_restorable_state_with_background_queue(
        &self,
        coder: &NsCoder,
        queue: &OperationQueue,
    ) {
        let _ = (coder, queue);
        match self.absent {}
    }

    /// `AppKit.NSDocument.restoreState(with:)`.
    #[cfg_attr(rydshift, rydshift_tool::apple(method = "restoreState(with:)"))]
    pub fn restore_state(&self, coder: &NsCoder) {
        let _ = coder;
        match self.absent {}
    }

    /// `AppKit.NSDocument.invalidateRestorableState()`.
    #[cfg_attr(rydshift, rydshift_tool::apple(method = "invalidateRestorableState()"))]
    pub fn invalidate_restorable_state(&self) {
        match self.absent {}
    }

    /// `AppKit.NSDocument.restorableStateKeyPaths`.
    #[cfg_attr(
        rydshift,
        rydshift_tool::apple(static_property = "restorableStateKeyPaths")
    )]
    pub fn restorable_state_key_paths(main: MainThread) -> Vec<String> {
        main.never()
    }

    /// `AppKit.NSDocument.lastComponentOfFileName`.
    #[cfg_attr(rydshift, rydshift_tool::apple(property = "lastComponentOfFileName"))]
    pub fn last_component_of_file_name(&self) -> String {
        match self.absent {}
    }
}

impl NsDocument {
    /// Sets `AppKit.NSDocument.lastComponentOfFileName`.
    #[cfg_attr(
        rydshift,
        rydshift_tool::apple(property = "lastComponentOfFileName", set)
    )]
    pub fn set_last_component_of_file_name(&self, value: &str) {
        let _ = value;
        match self.absent {}
    }

    /// `AppKit.NSDocument.objectSpecifier`.
    #[cfg_attr(rydshift, rydshift_tool::apple(property = "objectSpecifier"))]
    pub fn object_specifier(&self) -> NsScriptObjectSpecifier {
        match self.absent {}
    }

    /// `AppKit.NSDocument.userActivity`.
    #[cfg_attr(rydshift, rydshift_tool::apple(property = "userActivity"))]
    pub fn user_activity(&self) -> Option<NsUserActivity> {
        match self.absent {}
    }

    /// Sets `AppKit.NSDocument.userActivity`.
    #[cfg_attr(rydshift, rydshift_tool::apple(property = "userActivity", set))]
    pub fn set_user_activity(&self, value: Option<&NsUserActivity>) {
        let _ = value;
        match self.absent {}
    }

    /// `AppKit.NSDocument.updateUserActivityState(_:)`.
    #[cfg_attr(rydshift, rydshift_tool::apple(method = "updateUserActivityState(_:)"))]
    pub fn update_user_activity_state(&self, activity: &NsUserActivity) {
        let _ = activity;
        match self.absent {}
    }

    /// `AppKit.NSDocument.objectDidBeginEditing(_:)`.
    #[cfg_attr(rydshift, rydshift_tool::apple(method = "objectDidBeginEditing(_:)"))]
    pub fn object_did_begin_editing(&self, editor: &AnyNsEditor) {
        let _ = editor;
        match self.absent {}
    }

    /// `AppKit.NSDocument.objectDidEndEditing(_:)`.
    #[cfg_attr(rydshift, rydshift_tool::apple(method = "objectDidEndEditing(_:)"))]
    pub fn object_did_end_editing(&self, editor: &AnyNsEditor) {
        let _ = editor;
        match self.absent {}
    }

    /// `AppKit.NSDocument.validateMenuItem(_:)`.
    #[cfg_attr(rydshift, rydshift_tool::apple(method = "validateMenuItem(_:)"))]
    pub fn validate_menu_item(&self, menu_item: &NsMenuItem) -> bool {
        let _ = menu_item;
        match self.absent {}
    }

    /// `AppKit.NSDocument.restoreUserActivityState(_:)`.
    #[cfg_attr(
        rydshift,
        rydshift_tool::apple(method = "restoreUserActivityState(_:)")
    )]
    pub fn restore_user_activity_state(&self, user_activity: &NsUserActivity) {
        let _ = user_activity;
        match self.absent {}
    }

    /// `AppKit.NSDocument.presentedItemOperationQueue`.
    #[cfg_attr(
        rydshift,
        rydshift_tool::apple(property = "presentedItemOperationQueue")
    )]
    pub fn presented_item_operation_queue(&self) -> OperationQueue {
        match self.absent {}
    }
}

impl NsDocument {
    /// `AppKit.NSDocument.primaryPresentedItemURL`.
    #[cfg_attr(rydshift, rydshift_tool::apple(property = "primaryPresentedItemURL"))]
    pub fn primary_presented_item_url(&self) -> Option<Url> {
        match self.absent {}
    }

    /// `AppKit.NSDocument.presentedSubitemDidAppear(at:)`.
    #[cfg_attr(
        rydshift,
        rydshift_tool::apple(method = "presentedSubitemDidAppear(at:)")
    )]
    pub fn presented_subitem_did_appear(&self, url: &Url) {
        let _ = url;
        match self.absent {}
    }

    /// `AppKit.NSDocument.presentedSubitem(at:didMoveTo:)`.
    #[cfg_attr(
        rydshift,
        rydshift_tool::apple(method = "presentedSubitem(at:didMoveTo:)")
    )]
    pub fn presented_subitem_at_did_move_to(&self, old_url: &Url, new_url: &Url) {
        let _ = (old_url, new_url);
        match self.absent {}
    }

    /// `AppKit.NSDocument.presentedSubitemDidChange(at:)`.
    #[cfg_attr(
        rydshift,
        rydshift_tool::apple(method = "presentedSubitemDidChange(at:)")
    )]
    pub fn presented_subitem_did_change(&self, url: &Url) {
        let _ = url;
        match self.absent {}
    }

    /// `AppKit.NSDocument.presentedSubitem(at:didGain:)`.
    #[cfg_attr(
        rydshift,
        rydshift_tool::apple(method = "presentedSubitem(at:didGain:)")
    )]
    pub fn presented_subitem_at_did_gain(&self, url: &Url, version: &NsFileVersion) {
        let _ = (url, version);
        match self.absent {}
    }

    /// `AppKit.NSDocument.presentedSubitem(at:didLose:)`.
    #[cfg_attr(
        rydshift,
        rydshift_tool::apple(method = "presentedSubitem(at:didLose:)")
    )]
    pub fn presented_subitem_at_did_lose(&self, url: &Url, version: &NsFileVersion) {
        let _ = (url, version);
        match self.absent {}
    }

    /// `AppKit.NSDocument.presentedSubitem(at:didResolve:)`.
    #[cfg_attr(
        rydshift,
        rydshift_tool::apple(method = "presentedSubitem(at:didResolve:)")
    )]
    pub fn presented_subitem_at_did_resolve(&self, url: &Url, version: &NsFileVersion) {
        let _ = (url, version);
        match self.absent {}
    }
}

/// `AppKit.NSDocument.ChangeType`.
#[cfg_attr(rydshift, rydshift_tool::apple(raw = "AppKit.NSDocument.ChangeType"))]
#[derive(Clone, Copy, PartialEq, Eq, Hash, Debug)]
pub struct NsDocumentChangeType(pub usize);
