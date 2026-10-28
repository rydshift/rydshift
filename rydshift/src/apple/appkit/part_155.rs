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
    rydshift_tool::apple(cases = "AppKit.NSDocument.SaveOperationType")
)]
#[derive(Clone, Copy, PartialEq, Eq, Hash, Debug)]
pub enum NsDocumentSaveOperationType {
    #[cfg_attr(rydshift, rydshift_tool::apple(case = "saveOperation"))]
    SaveOperation,
    #[cfg_attr(rydshift, rydshift_tool::apple(case = "saveAsOperation"))]
    SaveAsOperation,
    #[cfg_attr(rydshift, rydshift_tool::apple(case = "saveToOperation"))]
    SaveToOperation,
    #[cfg_attr(rydshift, rydshift_tool::apple(case = "autosaveInPlaceOperation"))]
    AutosaveInPlaceOperation,
    #[cfg_attr(rydshift, rydshift_tool::apple(case = "autosaveElsewhereOperation"))]
    AutosaveElsewhereOperation,
    #[cfg_attr(rydshift, rydshift_tool::apple(case = "autosaveAsOperation"))]
    AutosaveAsOperation,
}

/// `AppKit.NSDragOperation`.
#[cfg_attr(rydshift, rydshift_tool::apple(structure = "AppKit.NSDragOperation"))]
pub struct NsDragOperation {
    pub(crate) absent: Absent,
}

impl Clone for NsDragOperation {
    #[cfg_attr(rydshift, rydshift_tool::apple(identity))]
    fn clone(&self) -> Self {
        match self.absent {}
    }
}

impl NsDragOperation {
    /// `AppKit.NSDragOperation.copy`.
    #[cfg_attr(rydshift, rydshift_tool::apple(static_property = "copy"))]
    pub fn copy(platform: Platform) -> NsDragOperation {
        platform.never()
    }

    /// `AppKit.NSDragOperation.link`.
    #[cfg_attr(rydshift, rydshift_tool::apple(static_property = "link"))]
    pub fn link(platform: Platform) -> NsDragOperation {
        platform.never()
    }

    /// `AppKit.NSDragOperation.generic`.
    #[cfg_attr(rydshift, rydshift_tool::apple(static_property = "generic"))]
    pub fn generic(platform: Platform) -> NsDragOperation {
        platform.never()
    }

    /// `AppKit.NSDragOperation.private`.
    #[cfg_attr(rydshift, rydshift_tool::apple(static_property = "private"))]
    pub fn private(platform: Platform) -> NsDragOperation {
        platform.never()
    }

    /// `AppKit.NSDragOperation.move`.
    #[cfg_attr(rydshift, rydshift_tool::apple(static_property = "move"))]
    pub fn move_(platform: Platform) -> NsDragOperation {
        platform.never()
    }

    /// `AppKit.NSDragOperation.delete`.
    #[cfg_attr(rydshift, rydshift_tool::apple(static_property = "delete"))]
    pub fn delete(platform: Platform) -> NsDragOperation {
        platform.never()
    }

    /// `AppKit.NSDragOperation.every`.
    #[cfg_attr(rydshift, rydshift_tool::apple(static_property = "every"))]
    pub fn every(platform: Platform) -> NsDragOperation {
        platform.never()
    }
}
