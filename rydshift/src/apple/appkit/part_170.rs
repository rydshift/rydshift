// AppKit, the Mac's interface.
//
// Written by `tooling/apple/` from the symbol graphs of Xcode build 17F42's SDKs:
// `pixi run generate:apple` writes it again; never edit it.

impl NsDocument {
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

    /// Sets `AppKit.NSDocument.previewRepresentableActivityItems`.
    #[cfg_attr(
        rydshift,
        rydshift_tool::apple(property = "previewRepresentableActivityItems", set)
    )]
    pub fn set_preview_representable_activity_items(
        &self,
        value: Option<&[&AnyNsPreviewRepresentableActivityItem]>,
    ) {
        let _ = value;
        match self.absent {}
    }

    /// `AppKit.NSDocument.isDocumentEdited`.
    #[cfg_attr(rydshift, rydshift_tool::apple(property = "isDocumentEdited"))]
    pub fn is_document_edited(&self) -> bool {
        match self.absent {}
    }

    /// `AppKit.NSDocument.isInViewingMode`.
    #[cfg_attr(rydshift, rydshift_tool::apple(property = "isInViewingMode"))]
    pub fn is_in_viewing_mode(&self) -> bool {
        match self.absent {}
    }

    /// `AppKit.NSDocument.updateChangeCount(_:)`.
    #[cfg_attr(rydshift, rydshift_tool::apple(method = "updateChangeCount(_:)"))]
    pub fn update_change_count(&self, change: NsDocumentChangeType) {
        let _ = change;
        match self.absent {}
    }

    /// `AppKit.NSDocument.updateChangeCount(withToken:for:)`.
    #[cfg_attr(
        rydshift,
        rydshift_tool::apple(method = "updateChangeCount(withToken:for:)")
    )]
    pub fn update_change_count_with_token_for(
        &self,
        change_count_token: &NsObject,
        save_operation: NsDocumentSaveOperationType,
    ) {
        let _ = (change_count_token, save_operation);
        match self.absent {}
    }

    /// `AppKit.NSDocument.undoManager`.
    #[cfg_attr(rydshift, rydshift_tool::apple(property = "undoManager"))]
    pub fn undo_manager(&self) -> Option<UndoManager> {
        match self.absent {}
    }

    /// Sets `AppKit.NSDocument.undoManager`.
    #[cfg_attr(rydshift, rydshift_tool::apple(property = "undoManager", set))]
    pub fn set_undo_manager(&self, value: Option<&UndoManager>) {
        let _ = value;
        match self.absent {}
    }
}

impl NsDocument {
    /// `AppKit.NSDocument.hasUndoManager`.
    #[cfg_attr(rydshift, rydshift_tool::apple(property = "hasUndoManager"))]
    pub fn has_undo_manager(&self) -> bool {
        match self.absent {}
    }

    /// Sets `AppKit.NSDocument.hasUndoManager`.
    #[cfg_attr(rydshift, rydshift_tool::apple(property = "hasUndoManager", set))]
    pub fn set_has_undo_manager(&self, value: bool) {
        let _ = value;
        match self.absent {}
    }

    /// `AppKit.NSDocument.makeWindowControllers()`.
    #[cfg_attr(rydshift, rydshift_tool::apple(method = "makeWindowControllers()"))]
    pub fn make_window_controllers(&self) {
        match self.absent {}
    }

    /// `AppKit.NSDocument.windowControllerWillLoadNib(_:)`.
    #[cfg_attr(
        rydshift,
        rydshift_tool::apple(method = "windowControllerWillLoadNib(_:)")
    )]
    pub fn window_controller_will_load_nib(&self, window_controller: &NsWindowController) {
        let _ = window_controller;
        match self.absent {}
    }

    /// `AppKit.NSDocument.windowControllerDidLoadNib(_:)`.
    #[cfg_attr(
        rydshift,
        rydshift_tool::apple(method = "windowControllerDidLoadNib(_:)")
    )]
    pub fn window_controller_did_load_nib(&self, window_controller: &NsWindowController) {
        let _ = window_controller;
        match self.absent {}
    }

    /// `AppKit.NSDocument.setWindow(_:)`.
    #[cfg_attr(rydshift, rydshift_tool::apple(method = "setWindow(_:)"))]
    pub fn set_window(&self, window: Option<&NsWindow>) {
        let _ = window;
        match self.absent {}
    }

    /// `AppKit.NSDocument.addWindowController(_:)`.
    #[cfg_attr(rydshift, rydshift_tool::apple(method = "addWindowController(_:)"))]
    pub fn add_window_controller(&self, window_controller: &NsWindowController) {
        let _ = window_controller;
        match self.absent {}
    }

    /// `AppKit.NSDocument.removeWindowController(_:)`.
    #[cfg_attr(rydshift, rydshift_tool::apple(method = "removeWindowController(_:)"))]
    pub fn remove_window_controller(&self, window_controller: &NsWindowController) {
        let _ = window_controller;
        match self.absent {}
    }

    /// `AppKit.NSDocument.showWindows()`.
    #[cfg_attr(rydshift, rydshift_tool::apple(method = "showWindows()"))]
    pub fn show_windows(&self) {
        match self.absent {}
    }

    /// `AppKit.NSDocument.windowControllers`.
    #[cfg_attr(rydshift, rydshift_tool::apple(property = "windowControllers"))]
    pub fn window_controllers(&self) -> Vec<NsWindowController> {
        match self.absent {}
    }
}
