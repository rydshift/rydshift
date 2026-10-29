// AppKit, the Mac's interface.
//
// Written by `tooling/apple/` from the symbol graphs of Xcode build 17F42's SDKs:
// `pixi run generate:apple` writes it again; never edit it.

impl NsDocument {
    /// `AppKit.NSDocument.backupFileURL`.
    #[cfg_attr(
        rydshift,
        rydshift_tool::apple(property = "backupFileURL", nonisolated)
    )]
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
        rydshift_tool::apple(
            property = "fileNameExtensionWasHiddenInLastRunSavePanel",
            nonisolated
        )
    )]
    pub fn file_name_extension_was_hidden_in_last_run_save_panel(&self) -> bool {
        match self.absent {}
    }

    /// `AppKit.NSDocument.fileTypeFromLastRunSavePanel`.
    #[cfg_attr(
        rydshift,
        rydshift_tool::apple(property = "fileTypeFromLastRunSavePanel", nonisolated)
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
    #[cfg_attr(
        rydshift,
        rydshift_tool::apple(static_property = "autosavesInPlace", nonisolated)
    )]
    pub fn autosaves_in_place(platform: Platform) -> bool {
        platform.never()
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
    #[cfg_attr(
        rydshift,
        rydshift_tool::apple(property = "autosavingFileType", nonisolated)
    )]
    pub fn autosaving_file_type(&self) -> Option<String> {
        match self.absent {}
    }

    /// `AppKit.NSDocument.autosavedContentsFileURL`.
    #[cfg_attr(
        rydshift,
        rydshift_tool::apple(property = "autosavedContentsFileURL", nonisolated)
    )]
    pub fn autosaved_contents_file_url(&self) -> Option<Url> {
        match self.absent {}
    }

    /// Sets `AppKit.NSDocument.autosavedContentsFileURL`.
    #[cfg_attr(
        rydshift,
        rydshift_tool::apple(property = "autosavedContentsFileURL", set, nonisolated)
    )]
    pub fn set_autosaved_contents_file_url(&self, value: Option<&Url>) {
        let _ = value;
        match self.absent {}
    }
}
