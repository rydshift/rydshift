// AppKit, the Mac's interface.
//
// Written by `tooling/apple/` from the symbol graphs of Xcode build 17F42's SDKs:
// `pixi run generate:apple` writes it again; never edit it.

impl NsDocument {
    /// `AppKit.NSDocument.scheduleAutosaving()`.
    #[cfg_attr(rydshift, rydshift_tool::apple(method = "scheduleAutosaving()"))]
    pub fn schedule_autosaving(&self) {
        match self.absent {}
    }

    /// `AppKit.NSDocument.hasUnautosavedChanges`.
    #[cfg_attr(rydshift, rydshift_tool::apple(property = "hasUnautosavedChanges"))]
    pub fn has_unautosaved_changes(&self) -> bool {
        match self.absent {}
    }

    /// `AppKit.NSDocument.autosavesInPlace`.
    #[cfg_attr(rydshift, rydshift_tool::apple(static_property = "autosavesInPlace"))]
    pub fn autosaves_in_place(main: MainThread) -> bool {
        main.never()
    }

    /// `AppKit.NSDocument.preservesVersions`.
    #[cfg_attr(rydshift, rydshift_tool::apple(static_property = "preservesVersions"))]
    pub fn preserves_versions(main: MainThread) -> bool {
        main.never()
    }

    /// `AppKit.NSDocument.browseVersions(_:)`.
    #[cfg_attr(rydshift, rydshift_tool::apple(method = "browseVersions(_:)"))]
    pub fn browse_versions(&self, sender: Option<&NsObject>) {
        let _ = sender;
        match self.absent {}
    }

    /// `AppKit.NSDocument.isBrowsingVersions`.
    #[cfg_attr(rydshift, rydshift_tool::apple(property = "isBrowsingVersions"))]
    pub fn is_browsing_versions(&self) -> bool {
        match self.absent {}
    }

    /// `AppKit.NSDocument.autosavesDrafts`.
    #[cfg_attr(rydshift, rydshift_tool::apple(static_property = "autosavesDrafts"))]
    pub fn autosaves_drafts(main: MainThread) -> bool {
        main.never()
    }

    /// `AppKit.NSDocument.autosavingFileType`.
    #[cfg_attr(rydshift, rydshift_tool::apple(property = "autosavingFileType"))]
    pub fn autosaving_file_type(&self) -> Option<String> {
        match self.absent {}
    }

    /// `AppKit.NSDocument.autosavedContentsFileURL`.
    #[cfg_attr(rydshift, rydshift_tool::apple(property = "autosavedContentsFileURL"))]
    pub fn autosaved_contents_file_url(&self) -> Option<Url> {
        match self.absent {}
    }

    /// Sets `AppKit.NSDocument.autosavedContentsFileURL`.
    #[cfg_attr(
        rydshift,
        rydshift_tool::apple(property = "autosavedContentsFileURL", set)
    )]
    pub fn set_autosaved_contents_file_url(&self, value: Option<&Url>) {
        let _ = value;
        match self.absent {}
    }
}

impl NsDocument {
    /// `AppKit.NSDocument.close()`.
    #[cfg_attr(rydshift, rydshift_tool::apple(method = "close()"))]
    pub fn close(&self) {
        match self.absent {}
    }

    /// `AppKit.NSDocument.duplicate(_:)`.
    #[cfg_attr(rydshift, rydshift_tool::apple(method = "duplicate(_:)"))]
    pub fn duplicate_option_ns_object(&self, sender: Option<&NsObject>) {
        let _ = sender;
        match self.absent {}
    }

    /// `AppKit.NSDocument.duplicate()`.
    #[cfg_attr(rydshift, rydshift_tool::apple(method = "duplicate()", throws))]
    pub fn duplicate(&self) -> Result<NsDocument, Error> {
        match self.absent {}
    }

    /// `AppKit.NSDocument.rename(_:)`.
    #[cfg_attr(rydshift, rydshift_tool::apple(method = "rename(_:)"))]
    pub fn rename(&self, sender: Option<&NsObject>) {
        let _ = sender;
        match self.absent {}
    }

    /// `AppKit.NSDocument.moveToUbiquityContainer(_:)`.
    #[cfg_attr(rydshift, rydshift_tool::apple(method = "moveToUbiquityContainer(_:)"))]
    pub fn move_to_ubiquity_container(&self, sender: Option<&NsObject>) {
        let _ = sender;
        match self.absent {}
    }

    /// `AppKit.NSDocument.move(_:)`.
    #[cfg_attr(rydshift, rydshift_tool::apple(method = "move(_:)"))]
    pub fn move_(&self, sender: Option<&NsObject>) {
        let _ = sender;
        match self.absent {}
    }

    /// `AppKit.NSDocument.lock(_:)`.
    #[cfg_attr(rydshift, rydshift_tool::apple(method = "lock(_:)"))]
    pub fn lock(&self, sender: Option<&NsObject>) {
        let _ = sender;
        match self.absent {}
    }

    /// `AppKit.NSDocument.unlock(_:)`.
    #[cfg_attr(rydshift, rydshift_tool::apple(method = "unlock(_:)"))]
    pub fn unlock(&self, sender: Option<&NsObject>) {
        let _ = sender;
        match self.absent {}
    }

    /// `AppKit.NSDocument.isLocked`.
    #[cfg_attr(rydshift, rydshift_tool::apple(property = "isLocked"))]
    pub fn is_locked(&self) -> bool {
        match self.absent {}
    }

    /// `AppKit.NSDocument.runPageLayout(_:)`.
    #[cfg_attr(rydshift, rydshift_tool::apple(method = "runPageLayout(_:)"))]
    pub fn run_page_layout(&self, sender: Option<&NsObject>) {
        let _ = sender;
        match self.absent {}
    }
}

impl NsDocument {
    /// `AppKit.NSDocument.preparePageLayout(_:)`.
    #[cfg_attr(rydshift, rydshift_tool::apple(method = "preparePageLayout(_:)"))]
    pub fn prepare_page_layout(&self, page_layout: &NsPageLayout) -> bool {
        let _ = page_layout;
        match self.absent {}
    }

    /// `AppKit.NSDocument.shouldChangePrintInfo(_:)`.
    #[cfg_attr(rydshift, rydshift_tool::apple(method = "shouldChangePrintInfo(_:)"))]
    pub fn should_change_print_info(&self, new_print_info: &NsPrintInfo) -> bool {
        let _ = new_print_info;
        match self.absent {}
    }

    /// `AppKit.NSDocument.printInfo`.
    #[cfg_attr(rydshift, rydshift_tool::apple(property = "printInfo"))]
    pub fn print_info(&self) -> NsPrintInfo {
        match self.absent {}
    }

    /// Sets `AppKit.NSDocument.printInfo`.
    #[cfg_attr(rydshift, rydshift_tool::apple(property = "printInfo", set))]
    pub fn set_print_info(&self, value: &NsPrintInfo) {
        let _ = value;
        match self.absent {}
    }

    /// `AppKit.NSDocument.printDocument(_:)`.
    #[cfg_attr(rydshift, rydshift_tool::apple(method = "printDocument(_:)"))]
    pub fn print_document(&self, sender: Option<&NsObject>) {
        let _ = sender;
        match self.absent {}
    }

    /// `AppKit.NSDocument.saveToPDF(_:)`.
    #[cfg_attr(rydshift, rydshift_tool::apple(method = "saveToPDF(_:)"))]
    pub fn save_to_pdf(&self, sender: Option<&NsObject>) {
        let _ = sender;
        match self.absent {}
    }

    /// `AppKit.NSDocument.pdfPrintOperation`.
    #[cfg_attr(rydshift, rydshift_tool::apple(property = "pdfPrintOperation"))]
    pub fn pdf_print_operation(&self) -> NsPrintOperation {
        match self.absent {}
    }

    /// `AppKit.NSDocument.allowsDocumentSharing`.
    #[cfg_attr(rydshift, rydshift_tool::apple(property = "allowsDocumentSharing"))]
    pub fn allows_document_sharing(&self) -> bool {
        match self.absent {}
    }

    /// `AppKit.NSDocument.prepare(_:)`.
    #[cfg_attr(rydshift, rydshift_tool::apple(method = "prepare(_:)"))]
    pub fn prepare(&self, sharing_service_picker: &NsSharingServicePicker) {
        let _ = sharing_service_picker;
        match self.absent {}
    }

    /// `AppKit.NSDocument.previewRepresentableActivityItems`.
    #[cfg_attr(
        rydshift,
        rydshift_tool::apple(property = "previewRepresentableActivityItems")
    )]
    pub fn preview_representable_activity_items(
        &self,
    ) -> Option<Vec<AnyNsPreviewRepresentableActivityItem>> {
        match self.absent {}
    }
}
