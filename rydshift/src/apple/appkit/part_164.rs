// AppKit, the Mac's interface.
//
// Written by `tooling/apple/` from the symbol graphs of Xcode build 17F42's SDKs:
// `pixi run generate:apple` writes it again; never edit it.

impl NsDocument {
    /// `AppKit.NSDocument.read(from:ofType:)`.
    #[cfg_attr(rydshift, rydshift_tool::apple(method = "read(from:ofType:)", throws))]
    pub fn read_from_of_type_u8(&self, data: &[u8], type_name: &str) -> Result<(), Error> {
        let _ = (data, type_name);
        match self.absent {}
    }

    /// `AppKit.NSDocument.isEntireFileLoaded`.
    #[cfg_attr(rydshift, rydshift_tool::apple(property = "isEntireFileLoaded"))]
    pub fn is_entire_file_loaded(&self) -> bool {
        match self.absent {}
    }

    /// `AppKit.NSDocument.write(to:ofType:)`.
    #[cfg_attr(rydshift, rydshift_tool::apple(method = "write(to:ofType:)", throws))]
    pub fn write_to_of_type(&self, url: &Url, type_name: &str) -> Result<(), Error> {
        let _ = (url, type_name);
        match self.absent {}
    }

    /// `AppKit.NSDocument.fileWrapper(ofType:)`.
    #[cfg_attr(
        rydshift,
        rydshift_tool::apple(method = "fileWrapper(ofType:)", throws)
    )]
    pub fn file_wrapper(&self, type_name: &str) -> Result<FileWrapper, Error> {
        let _ = type_name;
        match self.absent {}
    }

    /// `AppKit.NSDocument.data(ofType:)`.
    #[cfg_attr(rydshift, rydshift_tool::apple(method = "data(ofType:)", throws))]
    pub fn data(&self, type_name: &str) -> Result<Vec<u8>, Error> {
        let _ = type_name;
        match self.absent {}
    }

    /// `AppKit.NSDocument.unblockUserInteraction()`.
    #[cfg_attr(rydshift, rydshift_tool::apple(method = "unblockUserInteraction()"))]
    pub fn unblock_user_interaction(&self) {
        match self.absent {}
    }

    /// `AppKit.NSDocument.autosavingIsImplicitlyCancellable`.
    #[cfg_attr(
        rydshift,
        rydshift_tool::apple(property = "autosavingIsImplicitlyCancellable")
    )]
    pub fn autosaving_is_implicitly_cancellable(&self) -> bool {
        match self.absent {}
    }

    /// `AppKit.NSDocument.writeSafely(to:ofType:for:)`.
    #[cfg_attr(
        rydshift,
        rydshift_tool::apple(method = "writeSafely(to:ofType:for:)", throws)
    )]
    pub fn write_safely(
        &self,
        url: &Url,
        type_name: &str,
        save_operation: NsDocumentSaveOperationType,
    ) -> Result<(), Error> {
        let _ = (url, type_name, save_operation);
        match self.absent {}
    }

    /// `AppKit.NSDocument.write(to:ofType:for:originalContentsURL:)`.
    #[cfg_attr(
        rydshift,
        rydshift_tool::apple(method = "write(to:ofType:for:originalContentsURL:)", throws)
    )]
    pub fn write_to_of_type_for_original_contents_url(
        &self,
        url: &Url,
        type_name: &str,
        save_operation: NsDocumentSaveOperationType,
        absolute_original_contents_url: Option<&Url>,
    ) -> Result<(), Error> {
        let _ = (
            url,
            type_name,
            save_operation,
            absolute_original_contents_url,
        );
        match self.absent {}
    }

    /// `AppKit.NSDocument.keepBackupFile`.
    #[cfg_attr(rydshift, rydshift_tool::apple(property = "keepBackupFile"))]
    pub fn keep_backup_file(&self) -> bool {
        match self.absent {}
    }
}

impl NsDocument {
    /// `AppKit.NSDocument.backupFileURL`.
    #[cfg_attr(rydshift, rydshift_tool::apple(property = "backupFileURL"))]
    pub fn backup_file_url(&self) -> Option<Url> {
        match self.absent {}
    }

    /// `AppKit.NSDocument.save(_:)`.
    #[cfg_attr(rydshift, rydshift_tool::apple(method = "save(_:)"))]
    pub fn save(&self, sender: Option<&NsObject>) {
        let _ = sender;
        match self.absent {}
    }

    /// `AppKit.NSDocument.saveAs(_:)`.
    #[cfg_attr(rydshift, rydshift_tool::apple(method = "saveAs(_:)"))]
    pub fn save_as(&self, sender: Option<&NsObject>) {
        let _ = sender;
        match self.absent {}
    }

    /// `AppKit.NSDocument.saveTo(_:)`.
    #[cfg_attr(rydshift, rydshift_tool::apple(method = "saveTo(_:)"))]
    pub fn save_to(&self, sender: Option<&NsObject>) {
        let _ = sender;
        match self.absent {}
    }

    /// `AppKit.NSDocument.savePanelShowsFileFormatsControl`.
    #[cfg_attr(
        rydshift,
        rydshift_tool::apple(property = "savePanelShowsFileFormatsControl")
    )]
    pub fn save_panel_shows_file_formats_control(&self) -> bool {
        match self.absent {}
    }

    /// `AppKit.NSDocument.prepareSavePanel(_:)`.
    #[cfg_attr(rydshift, rydshift_tool::apple(method = "prepareSavePanel(_:)"))]
    pub fn prepare_save_panel(&self, save_panel: &NsSavePanel) -> bool {
        let _ = save_panel;
        match self.absent {}
    }

    /// `AppKit.NSDocument.fileNameExtensionWasHiddenInLastRunSavePanel`.
    #[cfg_attr(
        rydshift,
        rydshift_tool::apple(property = "fileNameExtensionWasHiddenInLastRunSavePanel")
    )]
    pub fn file_name_extension_was_hidden_in_last_run_save_panel(&self) -> bool {
        match self.absent {}
    }

    /// `AppKit.NSDocument.fileTypeFromLastRunSavePanel`.
    #[cfg_attr(
        rydshift,
        rydshift_tool::apple(property = "fileTypeFromLastRunSavePanel")
    )]
    pub fn file_type_from_last_run_save_panel(&self) -> Option<String> {
        match self.absent {}
    }

    /// `AppKit.NSDocument.canAsynchronouslyWrite(to:ofType:for:)`.
    #[cfg_attr(
        rydshift,
        rydshift_tool::apple(method = "canAsynchronouslyWrite(to:ofType:for:)")
    )]
    pub fn can_asynchronously_write(
        &self,
        url: &Url,
        type_name: &str,
        save_operation: NsDocumentSaveOperationType,
    ) -> bool {
        let _ = (url, type_name, save_operation);
        match self.absent {}
    }

    /// `AppKit.NSDocument.checkAutosavingSafety()`.
    #[cfg_attr(
        rydshift,
        rydshift_tool::apple(method = "checkAutosavingSafety()", throws)
    )]
    pub fn check_autosaving_safety(&self) -> Result<(), Error> {
        match self.absent {}
    }
}
