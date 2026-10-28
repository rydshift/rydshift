// AppKit, the Mac's interface.
//
// Written by `tooling/apple/` from the symbol graphs of Xcode build 17F42's SDKs:
// `pixi run generate:apple` writes it again; never edit it.

impl NsDocument {
    /// `AppKit.NSDocument.writableTypes`.
    #[cfg_attr(rydshift, rydshift_tool::apple(static_property = "writableTypes"))]
    pub fn writable_types(main: MainThread) -> Vec<String> {
        main.never()
    }

    /// `AppKit.NSDocument.isNativeType(_:)`.
    #[cfg_attr(rydshift, rydshift_tool::apple(static_method = "isNativeType(_:)"))]
    pub fn is_native_type(main: MainThread, type_: &str) -> bool {
        let _ = type_;
        main.never()
    }

    /// `AppKit.NSDocument.writableTypes(for:)`.
    #[cfg_attr(rydshift, rydshift_tool::apple(method = "writableTypes(for:)"))]
    pub fn writable_types_for(&self, save_operation: NsDocumentSaveOperationType) -> Vec<String> {
        let _ = save_operation;
        match self.absent {}
    }

    /// `AppKit.NSDocument.fileNameExtension(forType:saveOperation:)`.
    #[cfg_attr(
        rydshift,
        rydshift_tool::apple(method = "fileNameExtension(forType:saveOperation:)")
    )]
    pub fn file_name_extension(
        &self,
        type_name: &str,
        save_operation: NsDocumentSaveOperationType,
    ) -> Option<String> {
        let _ = (type_name, save_operation);
        match self.absent {}
    }

    /// `AppKit.NSDocument.usesUbiquitousStorage`.
    #[cfg_attr(
        rydshift,
        rydshift_tool::apple(static_property = "usesUbiquitousStorage")
    )]
    pub fn uses_ubiquitous_storage(main: MainThread) -> bool {
        main.never()
    }

    /// `AppKit.NSDocument.presentedItemURL`.
    #[cfg_attr(rydshift, rydshift_tool::apple(property = "presentedItemURL"))]
    pub fn presented_item_url(&self) -> Option<Url> {
        match self.absent {}
    }

    /// `AppKit.NSDocument.presentedItemDidMove(to:)`.
    #[cfg_attr(rydshift, rydshift_tool::apple(method = "presentedItemDidMove(to:)"))]
    pub fn presented_item_did_move(&self, new_url: &Url) {
        let _ = new_url;
        match self.absent {}
    }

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
}

impl NsDocument {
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
}

impl NsDocument {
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
}

/// `AppKit.NSDocument.ChangeType`.
#[cfg_attr(rydshift, rydshift_tool::apple(cases = "AppKit.NSDocument.ChangeType"))]
#[derive(Clone, Copy, PartialEq, Eq, Hash, Debug)]
pub enum NsDocumentChangeType {
    #[cfg_attr(rydshift, rydshift_tool::apple(case = "changeDone"))]
    ChangeDone,
    #[cfg_attr(rydshift, rydshift_tool::apple(case = "changeUndone"))]
    ChangeUndone,
    #[cfg_attr(rydshift, rydshift_tool::apple(case = "changeRedone"))]
    ChangeRedone,
    #[cfg_attr(rydshift, rydshift_tool::apple(case = "changeCleared"))]
    ChangeCleared,
    #[cfg_attr(rydshift, rydshift_tool::apple(case = "changeReadOtherContents"))]
    ChangeReadOtherContents,
    #[cfg_attr(rydshift, rydshift_tool::apple(case = "changeAutosaved"))]
    ChangeAutosaved,
    #[cfg_attr(rydshift, rydshift_tool::apple(case = "changeDiscardable"))]
    ChangeDiscardable,
}
