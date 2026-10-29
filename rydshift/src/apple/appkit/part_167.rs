// AppKit, the Mac's interface.
//
// Written by `tooling/apple/` from the symbol graphs of Xcode build 17F42's SDKs:
// `pixi run generate:apple` writes it again; never edit it.

impl NsDocument {
    /// Sets `AppKit.NSDocument.fileURL`.
    #[cfg_attr(rydshift, rydshift_tool::apple(property = "fileURL", set, nonisolated))]
    pub fn set_file_url(&self, value: Option<&Url>) {
        let _ = value;
        match self.absent {}
    }

    /// `AppKit.NSDocument.fileModificationDate`.
    #[cfg_attr(
        rydshift,
        rydshift_tool::apple(property = "fileModificationDate", nonisolated)
    )]
    pub fn file_modification_date(&self) -> Option<Date> {
        match self.absent {}
    }

    /// Sets `AppKit.NSDocument.fileModificationDate`.
    #[cfg_attr(
        rydshift,
        rydshift_tool::apple(property = "fileModificationDate", set, nonisolated)
    )]
    pub fn set_file_modification_date(&self, value: Option<&Date>) {
        let _ = value;
        match self.absent {}
    }

    /// `AppKit.NSDocument.isDraft`.
    #[cfg_attr(rydshift, rydshift_tool::apple(property = "isDraft", nonisolated))]
    pub fn is_draft(&self) -> bool {
        match self.absent {}
    }

    /// Sets `AppKit.NSDocument.isDraft`.
    #[cfg_attr(rydshift, rydshift_tool::apple(property = "isDraft", set, nonisolated))]
    pub fn set_is_draft(&self, value: bool) {
        let _ = value;
        match self.absent {}
    }

    /// `AppKit.NSDocument.continueActivity(_:)`.
    #[cfg_attr(
        rydshift,
        rydshift_tool::apple(method = "continueActivity(_:)", callback = "during")
    )]
    pub fn continue_activity(&self, block: Box<dyn FnMut()>) {
        let _ = block;
        match self.absent {}
    }

    /// `AppKit.NSDocument.performSynchronousFileAccess(_:)`.
    #[cfg_attr(
        rydshift,
        rydshift_tool::apple(
            method = "performSynchronousFileAccess(_:)",
            nonisolated,
            callback = "during"
        )
    )]
    pub fn perform_synchronous_file_access(&self, block: Box<dyn FnMut()>) {
        let _ = block;
        match self.absent {}
    }

    /// `AppKit.NSDocument.revertToSaved(_:)`.
    #[cfg_attr(rydshift, rydshift_tool::apple(method = "revertToSaved(_:)"))]
    pub fn revert_to_saved(&self, sender: Option<&NsObject>) {
        let _ = sender;
        match self.absent {}
    }

    /// `AppKit.NSDocument.revert(toContentsOf:ofType:)`.
    #[cfg_attr(
        rydshift,
        rydshift_tool::apple(method = "revert(toContentsOf:ofType:)", throws)
    )]
    pub fn revert(&self, url: &Url, type_name: &str) -> Result<(), Error> {
        let _ = (url, type_name);
        match self.absent {}
    }

    /// `AppKit.NSDocument.read(from:ofType:)`.
    #[cfg_attr(
        rydshift,
        rydshift_tool::apple(method = "read(from:ofType:)", throws, nonisolated)
    )]
    pub fn read_from_of_type_url(&self, url: &Url, type_name: &str) -> Result<(), Error> {
        let _ = (url, type_name);
        match self.absent {}
    }
}

impl NsDocument {
    /// `AppKit.NSDocument.read(from:ofType:)`.
    #[cfg_attr(
        rydshift,
        rydshift_tool::apple(method = "read(from:ofType:)", throws, nonisolated)
    )]
    pub fn read_from_of_type_file_wrapper(
        &self,
        file_wrapper: &FileWrapper,
        type_name: &str,
    ) -> Result<(), Error> {
        let _ = (file_wrapper, type_name);
        match self.absent {}
    }

    /// `AppKit.NSDocument.read(from:ofType:)`.
    #[cfg_attr(
        rydshift,
        rydshift_tool::apple(method = "read(from:ofType:)", throws, nonisolated)
    )]
    pub fn read_from_of_type_u8(&self, data: &[u8], type_name: &str) -> Result<(), Error> {
        let _ = (data, type_name);
        match self.absent {}
    }

    /// `AppKit.NSDocument.isEntireFileLoaded`.
    #[cfg_attr(
        rydshift,
        rydshift_tool::apple(property = "isEntireFileLoaded", nonisolated)
    )]
    pub fn is_entire_file_loaded(&self) -> bool {
        match self.absent {}
    }

    /// `AppKit.NSDocument.write(to:ofType:)`.
    #[cfg_attr(
        rydshift,
        rydshift_tool::apple(method = "write(to:ofType:)", throws, nonisolated)
    )]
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
    #[cfg_attr(
        rydshift,
        rydshift_tool::apple(method = "unblockUserInteraction()", nonisolated)
    )]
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
        rydshift_tool::apple(method = "writeSafely(to:ofType:for:)", throws, nonisolated)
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
        rydshift_tool::apple(
            method = "write(to:ofType:for:originalContentsURL:)",
            throws,
            nonisolated
        )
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
}
