// AppKit, the Mac's interface.
//
// Written by `tooling/apple/` from the symbol graphs of Xcode build 17F42's SDKs:
// `pixi run generate:apple` writes it again; never edit it.

impl NsDocumentController {
    /// `AppKit.NSDocumentController.newDocument(_:)`.
    #[cfg_attr(rydshift, rydshift_tool::apple(method = "newDocument(_:)"))]
    pub fn new_document(&self, sender: Option<&NsObject>) {
        let _ = sender;
        match self.absent {}
    }

    /// `AppKit.NSDocumentController.openUntitledDocumentAndDisplay(_:)`.
    #[cfg_attr(
        rydshift,
        rydshift_tool::apple(method = "openUntitledDocumentAndDisplay(_:)", throws)
    )]
    pub fn open_untitled_document_and_display(
        &self,
        display_document: bool,
    ) -> Result<NsDocument, Error> {
        let _ = display_document;
        match self.absent {}
    }

    /// `AppKit.NSDocumentController.makeUntitledDocument(ofType:)`.
    #[cfg_attr(
        rydshift,
        rydshift_tool::apple(method = "makeUntitledDocument(ofType:)", throws)
    )]
    pub fn make_untitled_document(&self, type_name: &str) -> Result<NsDocument, Error> {
        let _ = type_name;
        match self.absent {}
    }

    /// `AppKit.NSDocumentController.openDocument(_:)`.
    #[cfg_attr(rydshift, rydshift_tool::apple(method = "openDocument(_:)"))]
    pub fn open_document(&self, sender: Option<&NsObject>) {
        let _ = sender;
        match self.absent {}
    }

    /// `AppKit.NSDocumentController.urlsFromRunningOpenPanel()`.
    #[cfg_attr(rydshift, rydshift_tool::apple(method = "urlsFromRunningOpenPanel()"))]
    pub fn urls_from_running_open_panel(&self) -> Option<Vec<Url>> {
        match self.absent {}
    }

    /// `AppKit.NSDocumentController.runModalOpenPanel(_:forTypes:)`.
    #[cfg_attr(
        rydshift,
        rydshift_tool::apple(method = "runModalOpenPanel(_:forTypes:)")
    )]
    pub fn run_modal_open_panel(&self, open_panel: &NsOpenPanel, types: Option<&[&str]>) -> isize {
        let _ = (open_panel, types);
        match self.absent {}
    }

    /// `AppKit.NSDocumentController.beginOpenPanel()`.
    #[cfg_attr(
        rydshift,
        rydshift_tool::apple(method = "beginOpenPanel()", async, nonisolated)
    )]
    pub fn begin_open_panel(&self) -> Pending<Option<Vec<Url>>> {
        match self.absent {}
    }

    /// `AppKit.NSDocumentController.beginOpenPanel(_:forTypes:)`.
    #[cfg_attr(
        rydshift,
        rydshift_tool::apple(method = "beginOpenPanel(_:forTypes:)", async, nonisolated)
    )]
    pub fn begin_open_panel_for_types(
        &self,
        open_panel: &NsOpenPanel,
        in_types: Option<&[&str]>,
    ) -> Pending<isize> {
        let _ = (open_panel, in_types);
        match self.absent {}
    }

    /// `AppKit.NSDocumentController.openDocument(withContentsOf:display:)`.
    #[cfg_attr(
        rydshift,
        rydshift_tool::apple(
            method = "openDocument(withContentsOf:display:)",
            throws,
            async,
            nonisolated
        )
    )]
    pub fn open_document_with_contents_of_display(
        &self,
        url: &Url,
        display_document: bool,
    ) -> Pending<Result<(NsDocument, bool), Error>> {
        let _ = (url, display_document);
        match self.absent {}
    }

    /// `AppKit.NSDocumentController.makeDocument(withContentsOf:ofType:)`.
    #[cfg_attr(
        rydshift,
        rydshift_tool::apple(method = "makeDocument(withContentsOf:ofType:)", throws)
    )]
    pub fn make_document_with_contents_of_of_type(
        &self,
        url: &Url,
        type_name: &str,
    ) -> Result<NsDocument, Error> {
        let _ = (url, type_name);
        match self.absent {}
    }
}

impl NsDocumentController {
    /// `AppKit.NSDocumentController.reopenDocument(for:withContentsOf:display:)`.
    #[cfg_attr(
        rydshift,
        rydshift_tool::apple(
            method = "reopenDocument(for:withContentsOf:display:)",
            throws,
            async,
            nonisolated
        )
    )]
    pub fn reopen_document(
        &self,
        url_or_nil: Option<&Url>,
        contents_url: &Url,
        display_document: bool,
    ) -> Pending<Result<(NsDocument, bool), Error>> {
        let _ = (url_or_nil, contents_url, display_document);
        match self.absent {}
    }

    /// `AppKit.NSDocumentController.makeDocument(for:withContentsOf:ofType:)`.
    #[cfg_attr(
        rydshift,
        rydshift_tool::apple(method = "makeDocument(for:withContentsOf:ofType:)", throws)
    )]
    pub fn make_document_for_with_contents_of_of_type(
        &self,
        url_or_nil: Option<&Url>,
        contents_url: &Url,
        type_name: &str,
    ) -> Result<NsDocument, Error> {
        let _ = (url_or_nil, contents_url, type_name);
        match self.absent {}
    }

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
}
