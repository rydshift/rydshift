// AppKit, the Mac's interface.
//
// Written by `tooling/apple/` from the symbol graphs of Xcode build 17F42's SDKs:
// `pixi run generate:apple` writes it again; never edit it.

impl NsDocumentController {
    /// `AppKit.NSDocumentController.autosavingDelay`.
    #[cfg_attr(rydshift, rydshift_tool::apple(property = "autosavingDelay"))]
    pub fn autosaving_delay(&self) -> f64 {
        match self.absent {}
    }

    /// Sets `AppKit.NSDocumentController.autosavingDelay`.
    #[cfg_attr(rydshift, rydshift_tool::apple(property = "autosavingDelay", set))]
    pub fn set_autosaving_delay(&self, value: f64) {
        let _ = value;
        match self.absent {}
    }

    /// `AppKit.NSDocumentController.saveAllDocuments(_:)`.
    #[cfg_attr(rydshift, rydshift_tool::apple(method = "saveAllDocuments(_:)"))]
    pub fn save_all_documents(&self, sender: Option<&NsObject>) {
        let _ = sender;
        match self.absent {}
    }

    /// `AppKit.NSDocumentController.hasEditedDocuments`.
    #[cfg_attr(rydshift, rydshift_tool::apple(property = "hasEditedDocuments"))]
    pub fn has_edited_documents(&self) -> bool {
        match self.absent {}
    }

    /// `AppKit.NSDocumentController.duplicateDocument(withContentsOf:copying:displayName:)`.
    #[cfg_attr(
        rydshift,
        rydshift_tool::apple(
            method = "duplicateDocument(withContentsOf:copying:displayName:)",
            throws
        )
    )]
    pub fn duplicate_document(
        &self,
        url: &Url,
        duplicate_by_copying: bool,
        display_name_or_nil: Option<&str>,
    ) -> Result<NsDocument, Error> {
        let _ = (url, duplicate_by_copying, display_name_or_nil);
        match self.absent {}
    }

    /// `AppKit.NSDocumentController.allowsAutomaticShareMenu`.
    #[cfg_attr(rydshift, rydshift_tool::apple(property = "allowsAutomaticShareMenu"))]
    pub fn allows_automatic_share_menu(&self) -> bool {
        match self.absent {}
    }

    /// `AppKit.NSDocumentController.standardShareMenuItem()`.
    #[cfg_attr(rydshift, rydshift_tool::apple(method = "standardShareMenuItem()"))]
    pub fn standard_share_menu_item(&self) -> NsMenuItem {
        match self.absent {}
    }

    /// `AppKit.NSDocumentController.maximumRecentDocumentCount`.
    #[cfg_attr(
        rydshift,
        rydshift_tool::apple(property = "maximumRecentDocumentCount")
    )]
    pub fn maximum_recent_document_count(&self) -> isize {
        match self.absent {}
    }

    /// `AppKit.NSDocumentController.clearRecentDocuments(_:)`.
    #[cfg_attr(rydshift, rydshift_tool::apple(method = "clearRecentDocuments(_:)"))]
    pub fn clear_recent_documents(&self, sender: Option<&NsObject>) {
        let _ = sender;
        match self.absent {}
    }

    /// `AppKit.NSDocumentController.noteNewRecentDocument(_:)`.
    #[cfg_attr(rydshift, rydshift_tool::apple(method = "noteNewRecentDocument(_:)"))]
    pub fn note_new_recent_document(&self, document: &NsDocument) {
        let _ = document;
        match self.absent {}
    }
}

impl NsDocumentController {
    /// `AppKit.NSDocumentController.noteNewRecentDocumentURL(_:)`.
    #[cfg_attr(
        rydshift,
        rydshift_tool::apple(method = "noteNewRecentDocumentURL(_:)")
    )]
    pub fn note_new_recent_document_url(&self, url: &Url) {
        let _ = url;
        match self.absent {}
    }

    /// `AppKit.NSDocumentController.recentDocumentURLs`.
    #[cfg_attr(rydshift, rydshift_tool::apple(property = "recentDocumentURLs"))]
    pub fn recent_document_ur_ls(&self) -> Vec<Url> {
        match self.absent {}
    }

    /// `AppKit.NSDocumentController.defaultType`.
    #[cfg_attr(rydshift, rydshift_tool::apple(property = "defaultType"))]
    pub fn default_type(&self) -> Option<String> {
        match self.absent {}
    }

    /// `AppKit.NSDocumentController.typeForContents(of:)`.
    #[cfg_attr(
        rydshift,
        rydshift_tool::apple(method = "typeForContents(of:)", throws)
    )]
    pub fn type_for_contents(&self, url: &Url) -> Result<String, Error> {
        let _ = url;
        match self.absent {}
    }

    /// `AppKit.NSDocumentController.documentClassNames`.
    #[cfg_attr(rydshift, rydshift_tool::apple(property = "documentClassNames"))]
    pub fn document_class_names(&self) -> Vec<String> {
        match self.absent {}
    }

    /// `AppKit.NSDocumentController.displayName(forType:)`.
    #[cfg_attr(rydshift, rydshift_tool::apple(method = "displayName(forType:)"))]
    pub fn display_name(&self, type_name: &str) -> Option<String> {
        let _ = type_name;
        match self.absent {}
    }

    /// `AppKit.NSDocumentController.validateUserInterfaceItem(_:)`.
    #[cfg_attr(
        rydshift,
        rydshift_tool::apple(method = "validateUserInterfaceItem(_:)")
    )]
    pub fn validate_user_interface_item(&self, item: &AnyNsValidatedUserInterfaceItem) -> bool {
        let _ = item;
        match self.absent {}
    }

    /// `AppKit.NSDocumentController.validateMenuItem(_:)`.
    #[cfg_attr(rydshift, rydshift_tool::apple(method = "validateMenuItem(_:)"))]
    pub fn validate_menu_item(&self, menu_item: &NsMenuItem) -> bool {
        let _ = menu_item;
        match self.absent {}
    }

    /// `AppKit.NSDocumentController.encode(with:)`.
    #[cfg_attr(rydshift, rydshift_tool::apple(method = "encode(with:)"))]
    pub fn encode(&self, coder: &NsCoder) {
        let _ = coder;
        match self.absent {}
    }
}

/// `AppKit.NSDocument.SaveOperationType`.
#[cfg_attr(
    rydshift,
    rydshift_tool::apple(raw = "AppKit.NSDocument.SaveOperationType")
)]
#[derive(Clone, Copy, PartialEq, Eq, Hash, Debug)]
pub struct NsDocumentSaveOperationType(pub usize);

impl NsDocumentSaveOperationType {
    /// `AppKit.NSDocument.SaveOperationType.saveOperation`.
    pub const SAVE_OPERATION: NsDocumentSaveOperationType = NsDocumentSaveOperationType(0);

    /// `AppKit.NSDocument.SaveOperationType.saveAsOperation`.
    pub const SAVE_AS_OPERATION: NsDocumentSaveOperationType = NsDocumentSaveOperationType(1);

    /// `AppKit.NSDocument.SaveOperationType.saveToOperation`.
    pub const SAVE_TO_OPERATION: NsDocumentSaveOperationType = NsDocumentSaveOperationType(2);

    /// `AppKit.NSDocument.SaveOperationType.autosaveInPlaceOperation`.
    pub const AUTOSAVE_IN_PLACE_OPERATION: NsDocumentSaveOperationType =
        NsDocumentSaveOperationType(4);

    /// `AppKit.NSDocument.SaveOperationType.autosaveElsewhereOperation`.
    pub const AUTOSAVE_ELSEWHERE_OPERATION: NsDocumentSaveOperationType =
        NsDocumentSaveOperationType(3);

    /// `AppKit.NSDocument.SaveOperationType.autosaveAsOperation`.
    pub const AUTOSAVE_AS_OPERATION: NsDocumentSaveOperationType = NsDocumentSaveOperationType(5);
}

/// `AppKit.NSDragOperation`.
#[cfg_attr(
    rydshift,
    rydshift_tool::apple(raw = "AppKit.NSDragOperation", options)
)]
#[derive(Clone, Copy, PartialEq, Eq, Hash, Debug)]
pub struct NsDragOperation(pub usize);

impl std::ops::BitOr for NsDragOperation {
    type Output = NsDragOperation;

    fn bitor(self, other: NsDragOperation) -> NsDragOperation {
        NsDragOperation(self.0 | other.0)
    }
}

impl NsDragOperation {
    /// `AppKit.NSDragOperation.copy`.
    pub const COPY: NsDragOperation = NsDragOperation(1);

    /// `AppKit.NSDragOperation.link`.
    pub const LINK: NsDragOperation = NsDragOperation(2);

    /// `AppKit.NSDragOperation.generic`.
    pub const GENERIC: NsDragOperation = NsDragOperation(4);

    /// `AppKit.NSDragOperation.private`.
    pub const PRIVATE: NsDragOperation = NsDragOperation(8);

    /// `AppKit.NSDragOperation.move`.
    pub const MOVE: NsDragOperation = NsDragOperation(16);

    /// `AppKit.NSDragOperation.delete`.
    pub const DELETE: NsDragOperation = NsDragOperation(32);

    /// `AppKit.NSDragOperation.every`.
    pub const EVERY: NsDragOperation = NsDragOperation(18446744073709551615);
}

/// `AppKit.NSDraggingContext`.
#[cfg_attr(rydshift, rydshift_tool::apple(raw = "AppKit.NSDraggingContext"))]
#[derive(Clone, Copy, PartialEq, Eq, Hash, Debug)]
pub struct NsDraggingContext(pub isize);
