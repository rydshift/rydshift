// UIKit, the interface of iOS and Mac Catalyst.
//
// Written by `tooling/apple/` from the symbol graphs of Xcode build 17F42's SDKs:
// `pixi run generate:apple` writes it again; never edit it.

impl UiDocument {
    /// `UIKit.UIDocument.init(fileURL:)`.
    #[cfg_attr(rydshift, rydshift_tool::apple(init = "init(fileURL:)"))]
    pub fn with_file_url(platform: Platform, url: &Url) -> UiDocument {
        let _ = url;
        platform.never()
    }

    /// `UIKit.UIDocument.fileURL`.
    #[cfg_attr(rydshift, rydshift_tool::apple(property = "fileURL"))]
    pub fn file_url(&self) -> Url {
        match self.absent {}
    }

    /// `UIKit.UIDocument.localizedName`.
    #[cfg_attr(rydshift, rydshift_tool::apple(property = "localizedName"))]
    pub fn localized_name(&self) -> String {
        match self.absent {}
    }

    /// `UIKit.UIDocument.fileType`.
    #[cfg_attr(rydshift, rydshift_tool::apple(property = "fileType"))]
    pub fn file_type(&self) -> Option<String> {
        match self.absent {}
    }

    /// `UIKit.UIDocument.fileModificationDate`.
    #[cfg_attr(rydshift, rydshift_tool::apple(property = "fileModificationDate"))]
    pub fn file_modification_date(&self) -> Option<Date> {
        match self.absent {}
    }

    /// Sets `UIKit.UIDocument.fileModificationDate`.
    #[cfg_attr(rydshift, rydshift_tool::apple(property = "fileModificationDate", set))]
    pub fn set_file_modification_date(&self, value: Option<&Date>) {
        let _ = value;
        match self.absent {}
    }

    /// `UIKit.UIDocument.documentState`.
    #[cfg_attr(rydshift, rydshift_tool::apple(property = "documentState"))]
    pub fn document_state(&self) -> UiDocumentState {
        match self.absent {}
    }

    /// `UIKit.UIDocument.progress`.
    #[cfg_attr(rydshift, rydshift_tool::apple(property = "progress"))]
    pub fn progress(&self) -> Option<Progress> {
        match self.absent {}
    }

    /// `UIKit.UIDocument.load(fromContents:ofType:)`.
    #[cfg_attr(
        rydshift,
        rydshift_tool::apple(method = "load(fromContents:ofType:)", throws)
    )]
    pub fn load(&self, contents: &NsObject, type_name: Option<&str>) -> Result<(), Error> {
        let _ = (contents, type_name);
        match self.absent {}
    }

    /// `UIKit.UIDocument.disableEditing()`.
    #[cfg_attr(rydshift, rydshift_tool::apple(method = "disableEditing()"))]
    pub fn disable_editing(&self) {
        match self.absent {}
    }
}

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
