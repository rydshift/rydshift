// AppKit, the Mac's interface.
//
// Written by `tooling/apple/` from the symbol graphs of Xcode build 17F42's SDKs:
// `pixi run generate:apple` writes it again; never edit it.

impl NsDocumentController {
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
}

impl NsDocumentController {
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

impl NsDraggingContext {
    /// `AppKit.NSDraggingContext.outsideApplication`.
    pub const OUTSIDE_APPLICATION: NsDraggingContext = NsDraggingContext(0);

    /// `AppKit.NSDraggingContext.withinApplication`.
    pub const WITHIN_APPLICATION: NsDraggingContext = NsDraggingContext(1);
}

/// `any AppKit.NSDraggingDestination`.
#[cfg_attr(
    rydshift,
    rydshift_tool::apple(protocol = "AppKit.NSDraggingDestination")
)]
pub struct AnyNsDraggingDestination {
    pub(crate) absent: Absent,
}

impl Clone for AnyNsDraggingDestination {
    #[cfg_attr(rydshift, rydshift_tool::apple(identity))]
    fn clone(&self) -> Self {
        match self.absent {}
    }
}

impl AnyNsDraggingDestination {
    /// Whether `other` is the same object.
    #[cfg_attr(rydshift, rydshift_tool::apple(identical))]
    pub fn identical(&self, other: &AnyNsDraggingDestination) -> bool {
        let _ = other;
        match self.absent {}
    }
}

impl AnyNsDraggingDestination {
    /// An object that conforms to `AppKit.NSDraggingDestination` by `value`'s impl of `NsDraggingDestination`, holding `value` until
    /// the platform and Rust let go of it.
    #[cfg_attr(rydshift, rydshift_tool::apple(adapt))]
    pub fn new<T: NsDraggingDestination>(main: MainThread, value: T) -> AnyNsDraggingDestination {
        let _ = value;
        main.never()
    }
}
