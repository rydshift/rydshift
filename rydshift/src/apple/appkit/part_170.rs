// AppKit, the Mac's interface.
//
// Written by `tooling/apple/` from the symbol graphs of Xcode build 17F42's SDKs:
// `pixi run generate:apple` writes it again; never edit it.

impl NsDocument {
    /// `AppKit.NSDocument.defaultDraftName()`.
    #[cfg_attr(rydshift, rydshift_tool::apple(method = "defaultDraftName()"))]
    pub fn default_draft_name(&self) -> String {
        match self.absent {}
    }

    /// `AppKit.NSDocument.windowForSheet`.
    #[cfg_attr(rydshift, rydshift_tool::apple(property = "windowForSheet"))]
    pub fn window_for_sheet(&self) -> Option<NsWindow> {
        match self.absent {}
    }

    /// `AppKit.NSDocument.readableTypes`.
    #[cfg_attr(rydshift, rydshift_tool::apple(static_property = "readableTypes"))]
    pub fn readable_types(main: MainThread) -> Vec<String> {
        main.never()
    }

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

    /// `AppKit.NSDocument.validateUserInterfaceItem(_:)`.
    #[cfg_attr(
        rydshift,
        rydshift_tool::apple(method = "validateUserInterfaceItem(_:)")
    )]
    pub fn validate_user_interface_item(&self, item: &AnyNsValidatedUserInterfaceItem) -> bool {
        let _ = item;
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
}

impl NsDocument {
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

    /// `AppKit.NSDocument.presentedItemDidResolveConflict(_:)`.
    #[cfg_attr(
        rydshift,
        rydshift_tool::apple(method = "presentedItemDidResolveConflict(_:)")
    )]
    pub fn presented_item_did_resolve_conflict(&self, version: &NsFileVersion) {
        let _ = version;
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
