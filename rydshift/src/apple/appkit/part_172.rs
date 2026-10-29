// AppKit, the Mac's interface.
//
// Written by `tooling/apple/` from the symbol graphs of Xcode build 17F42's SDKs:
// `pixi run generate:apple` writes it again; never edit it.

impl NsDocument {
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
}

impl NsDocument {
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

impl NsDocumentChangeType {
    /// `AppKit.NSDocument.ChangeType.changeDone`.
    pub const CHANGE_DONE: NsDocumentChangeType = NsDocumentChangeType(0);

    /// `AppKit.NSDocument.ChangeType.changeUndone`.
    pub const CHANGE_UNDONE: NsDocumentChangeType = NsDocumentChangeType(1);

    /// `AppKit.NSDocument.ChangeType.changeRedone`.
    pub const CHANGE_REDONE: NsDocumentChangeType = NsDocumentChangeType(5);

    /// `AppKit.NSDocument.ChangeType.changeCleared`.
    pub const CHANGE_CLEARED: NsDocumentChangeType = NsDocumentChangeType(2);

    /// `AppKit.NSDocument.ChangeType.changeReadOtherContents`.
    pub const CHANGE_READ_OTHER_CONTENTS: NsDocumentChangeType = NsDocumentChangeType(3);

    /// `AppKit.NSDocument.ChangeType.changeAutosaved`.
    pub const CHANGE_AUTOSAVED: NsDocumentChangeType = NsDocumentChangeType(4);

    /// `AppKit.NSDocument.ChangeType.changeDiscardable`.
    pub const CHANGE_DISCARDABLE: NsDocumentChangeType = NsDocumentChangeType(256);
}

/// `AppKit.NSDocumentController`.
#[cfg_attr(
    rydshift,
    rydshift_tool::apple(class = "AppKit.NSDocumentController", main_actor)
)]
pub struct NsDocumentController {
    pub(crate) absent: Absent,
    /// Keeps the value on the main thread, which made it.
    local: PhantomData<*const ()>,
}

impl Clone for NsDocumentController {
    #[cfg_attr(rydshift, rydshift_tool::apple(identity))]
    fn clone(&self) -> Self {
        let _ = self.local;
        match self.absent {}
    }
}

impl NsDocumentController {
    /// The value as a `ObjectiveC.NSObject`, a class it descends from.
    #[cfg_attr(rydshift, rydshift_tool::apple(upcast))]
    pub fn as_ns_object(&self) -> NsObject {
        match self.absent {}
    }

    /// The value, where `object` is a `AppKit.NSDocumentController`.
    #[cfg_attr(rydshift, rydshift_tool::apple(downcast))]
    pub fn downcast(object: &NsObject) -> Option<NsDocumentController> {
        let _ = object;
        None
    }

    /// Whether `other` is the same object.
    #[cfg_attr(rydshift, rydshift_tool::apple(identical))]
    pub fn identical(&self, other: &NsDocumentController) -> bool {
        let _ = other;
        match self.absent {}
    }
}

impl NsDocumentController {
    /// `AppKit.NSDocumentController.shared`.
    #[cfg_attr(rydshift, rydshift_tool::apple(static_property = "shared"))]
    pub fn shared(main: MainThread) -> NsDocumentController {
        main.never()
    }

    /// `AppKit.NSDocumentController.init()`.
    #[cfg_attr(rydshift, rydshift_tool::apple(init = "init()"))]
    pub fn new(main: MainThread) -> NsDocumentController {
        main.never()
    }

    /// `AppKit.NSDocumentController.init(coder:)`.
    #[cfg_attr(rydshift, rydshift_tool::apple(init = "init(coder:)"))]
    pub fn with_coder(main: MainThread, coder: &NsCoder) -> Option<NsDocumentController> {
        let _ = coder;
        main.never()
    }

    /// `AppKit.NSDocumentController.documents`.
    #[cfg_attr(rydshift, rydshift_tool::apple(property = "documents"))]
    pub fn documents(&self) -> Vec<NsDocument> {
        match self.absent {}
    }

    /// `AppKit.NSDocumentController.currentDocument`.
    #[cfg_attr(rydshift, rydshift_tool::apple(property = "currentDocument"))]
    pub fn current_document(&self) -> Option<NsDocument> {
        match self.absent {}
    }

    /// `AppKit.NSDocumentController.currentDirectory`.
    #[cfg_attr(rydshift, rydshift_tool::apple(property = "currentDirectory"))]
    pub fn current_directory(&self) -> Option<String> {
        match self.absent {}
    }

    /// `AppKit.NSDocumentController.document(for:)`.
    #[cfg_attr(rydshift, rydshift_tool::apple(method = "document(for:)"))]
    pub fn document_for_url(&self, url: &Url) -> Option<NsDocument> {
        let _ = url;
        match self.absent {}
    }

    /// `AppKit.NSDocumentController.document(for:)`.
    #[cfg_attr(rydshift, rydshift_tool::apple(method = "document(for:)"))]
    pub fn document_for_ns_window(&self, window: &NsWindow) -> Option<NsDocument> {
        let _ = window;
        match self.absent {}
    }

    /// `AppKit.NSDocumentController.addDocument(_:)`.
    #[cfg_attr(rydshift, rydshift_tool::apple(method = "addDocument(_:)"))]
    pub fn add_document(&self, document: &NsDocument) {
        let _ = document;
        match self.absent {}
    }

    /// `AppKit.NSDocumentController.removeDocument(_:)`.
    #[cfg_attr(rydshift, rydshift_tool::apple(method = "removeDocument(_:)"))]
    pub fn remove_document(&self, document: &NsDocument) {
        let _ = document;
        match self.absent {}
    }
}
