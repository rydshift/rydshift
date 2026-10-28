// AppKit, the Mac's interface.
//
// Written by `tooling/apple/` from the symbol graphs of Xcode build 17F42's SDKs:
// `pixi run generate:apple` writes it again; never edit it.

impl NsDocument {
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
}

impl NsDocument {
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

    /// `AppKit.NSDocument.displayName`.
    #[cfg_attr(rydshift, rydshift_tool::apple(property = "displayName"))]
    pub fn display_name(&self) -> Option<String> {
        match self.absent {}
    }

    /// Sets `AppKit.NSDocument.displayName`.
    #[cfg_attr(rydshift, rydshift_tool::apple(property = "displayName", set))]
    pub fn set_display_name(&self, value: Option<&str>) {
        let _ = value;
        match self.absent {}
    }

    /// `AppKit.NSDocument.defaultDraftName()`.
    #[cfg_attr(rydshift, rydshift_tool::apple(method = "defaultDraftName()"))]
    pub fn default_draft_name(&self) -> String {
        match self.absent {}
    }
}

impl NsDocument {
    /// `AppKit.NSDocument.windowForSheet`.
    #[cfg_attr(rydshift, rydshift_tool::apple(property = "windowForSheet"))]
    pub fn window_for_sheet(&self) -> Option<NsWindow> {
        match self.absent {}
    }

    /// `AppKit.NSDocument.readableTypes`.
    #[cfg_attr(rydshift, rydshift_tool::apple(static_property = "readableTypes"))]
    pub fn readable_types(main: MainThread) -> Vec<String> {
        main.never()
    }

    /// `AppKit.NSDocument.writableTypes`.
    #[cfg_attr(rydshift, rydshift_tool::apple(static_property = "writableTypes"))]
    pub fn writable_types(main: MainThread) -> Vec<String> {
        main.never()
    }

    /// `AppKit.NSDocument.isNativeType(_:)`.
    #[cfg_attr(rydshift, rydshift_tool::apple(static_method = "isNativeType(_:)"))]
    pub fn is_native_type(main: MainThread, type_: &str) -> bool {
        let _ = type_;
        main.never()
    }

    /// `AppKit.NSDocument.writableTypes(for:)`.
    #[cfg_attr(rydshift, rydshift_tool::apple(method = "writableTypes(for:)"))]
    pub fn writable_types_for(&self, save_operation: NsDocumentSaveOperationType) -> Vec<String> {
        let _ = save_operation;
        match self.absent {}
    }

    /// `AppKit.NSDocument.fileNameExtension(forType:saveOperation:)`.
    #[cfg_attr(
        rydshift,
        rydshift_tool::apple(method = "fileNameExtension(forType:saveOperation:)")
    )]
    pub fn file_name_extension(
        &self,
        type_name: &str,
        save_operation: NsDocumentSaveOperationType,
    ) -> Option<String> {
        let _ = (type_name, save_operation);
        match self.absent {}
    }

    /// `AppKit.NSDocument.validateUserInterfaceItem(_:)`.
    #[cfg_attr(
        rydshift,
        rydshift_tool::apple(method = "validateUserInterfaceItem(_:)")
    )]
    pub fn validate_user_interface_item(&self, item: &AnyNsValidatedUserInterfaceItem) -> bool {
        let _ = item;
        match self.absent {}
    }

    /// `AppKit.NSDocument.usesUbiquitousStorage`.
    #[cfg_attr(
        rydshift,
        rydshift_tool::apple(static_property = "usesUbiquitousStorage")
    )]
    pub fn uses_ubiquitous_storage(main: MainThread) -> bool {
        main.never()
    }

    /// `AppKit.NSDocument.presentedItemURL`.
    #[cfg_attr(rydshift, rydshift_tool::apple(property = "presentedItemURL"))]
    pub fn presented_item_url(&self) -> Option<Url> {
        match self.absent {}
    }

    /// `AppKit.NSDocument.presentedItemDidMove(to:)`.
    #[cfg_attr(rydshift, rydshift_tool::apple(method = "presentedItemDidMove(to:)"))]
    pub fn presented_item_did_move(&self, new_url: &Url) {
        let _ = new_url;
        match self.absent {}
    }
}
