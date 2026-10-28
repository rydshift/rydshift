// AppKit, the Mac's interface.
//
// Written by `tooling/apple/` from the symbol graphs of Xcode build 17F42's SDKs:
// `pixi run generate:apple` writes it again; never edit it.

impl NsSavePanel {
    /// `AppKit.NSSavePanel.title`.
    #[cfg_attr(rydshift, rydshift_tool::apple(property = "title"))]
    pub fn title(&self) -> Option<String> {
        match self.absent {}
    }

    /// Sets `AppKit.NSSavePanel.title`.
    #[cfg_attr(rydshift, rydshift_tool::apple(property = "title", set))]
    pub fn set_title(&self, value: Option<&str>) {
        let _ = value;
        match self.absent {}
    }

    /// `AppKit.NSSavePanel.nameFieldLabel`.
    #[cfg_attr(rydshift, rydshift_tool::apple(property = "nameFieldLabel"))]
    pub fn name_field_label(&self) -> Option<String> {
        match self.absent {}
    }

    /// Sets `AppKit.NSSavePanel.nameFieldLabel`.
    #[cfg_attr(rydshift, rydshift_tool::apple(property = "nameFieldLabel", set))]
    pub fn set_name_field_label(&self, value: Option<&str>) {
        let _ = value;
        match self.absent {}
    }

    /// `AppKit.NSSavePanel.nameFieldStringValue`.
    #[cfg_attr(rydshift, rydshift_tool::apple(property = "nameFieldStringValue"))]
    pub fn name_field_string_value(&self) -> String {
        match self.absent {}
    }

    /// Sets `AppKit.NSSavePanel.nameFieldStringValue`.
    #[cfg_attr(rydshift, rydshift_tool::apple(property = "nameFieldStringValue", set))]
    pub fn set_name_field_string_value(&self, value: &str) {
        let _ = value;
        match self.absent {}
    }

    /// `AppKit.NSSavePanel.message`.
    #[cfg_attr(rydshift, rydshift_tool::apple(property = "message"))]
    pub fn message(&self) -> Option<String> {
        match self.absent {}
    }

    /// Sets `AppKit.NSSavePanel.message`.
    #[cfg_attr(rydshift, rydshift_tool::apple(property = "message", set))]
    pub fn set_message(&self, value: Option<&str>) {
        let _ = value;
        match self.absent {}
    }

    /// `AppKit.NSSavePanel.showsHiddenFiles`.
    #[cfg_attr(rydshift, rydshift_tool::apple(property = "showsHiddenFiles"))]
    pub fn shows_hidden_files(&self) -> bool {
        match self.absent {}
    }

    /// Sets `AppKit.NSSavePanel.showsHiddenFiles`.
    #[cfg_attr(rydshift, rydshift_tool::apple(property = "showsHiddenFiles", set))]
    pub fn set_shows_hidden_files(&self, value: bool) {
        let _ = value;
        match self.absent {}
    }
}

impl NsSavePanel {
    /// `AppKit.NSSavePanel.showsTagField`.
    #[cfg_attr(rydshift, rydshift_tool::apple(property = "showsTagField"))]
    pub fn shows_tag_field(&self) -> bool {
        match self.absent {}
    }

    /// Sets `AppKit.NSSavePanel.showsTagField`.
    #[cfg_attr(rydshift, rydshift_tool::apple(property = "showsTagField", set))]
    pub fn set_shows_tag_field(&self, value: bool) {
        let _ = value;
        match self.absent {}
    }

    /// `AppKit.NSSavePanel.tagNames`.
    #[cfg_attr(rydshift, rydshift_tool::apple(property = "tagNames"))]
    pub fn tag_names(&self) -> Option<Vec<String>> {
        match self.absent {}
    }

    /// Sets `AppKit.NSSavePanel.tagNames`.
    #[cfg_attr(rydshift, rydshift_tool::apple(property = "tagNames", set))]
    pub fn set_tag_names(&self, value: Option<&[&str]>) {
        let _ = value;
        match self.absent {}
    }

    /// `AppKit.NSSavePanel.showsContentTypes`.
    #[cfg_attr(rydshift, rydshift_tool::apple(property = "showsContentTypes"))]
    pub fn shows_content_types(&self) -> bool {
        match self.absent {}
    }

    /// Sets `AppKit.NSSavePanel.showsContentTypes`.
    #[cfg_attr(rydshift, rydshift_tool::apple(property = "showsContentTypes", set))]
    pub fn set_shows_content_types(&self, value: bool) {
        let _ = value;
        match self.absent {}
    }

    /// `AppKit.NSSavePanel.validateVisibleColumns()`.
    #[cfg_attr(rydshift, rydshift_tool::apple(method = "validateVisibleColumns()"))]
    pub fn validate_visible_columns(&self) {
        match self.absent {}
    }

    /// `AppKit.NSSavePanel.ok(_:)`.
    #[cfg_attr(rydshift, rydshift_tool::apple(method = "ok(_:)"))]
    pub fn ok(&self, sender: Option<&NsObject>) {
        let _ = sender;
        match self.absent {}
    }

    /// `AppKit.NSSavePanel.cancel(_:)`.
    #[cfg_attr(rydshift, rydshift_tool::apple(method = "cancel(_:)"))]
    pub fn cancel(&self, sender: Option<&NsObject>) {
        let _ = sender;
        match self.absent {}
    }

    /// `AppKit.NSSavePanel.beginSheetModal(for:completionHandler:)`.
    #[cfg_attr(
        rydshift,
        rydshift_tool::apple(
            method = "beginSheetModal(for:completionHandler:)",
            callback = "main"
        )
    )]
    pub fn begin_sheet_modal(
        &self,
        window: &NsWindow,
        handler: Box<dyn FnMut(NsApplicationModalResponse)>,
    ) {
        let _ = (window, handler);
        match self.absent {}
    }
}

impl NsSavePanel {
    /// `AppKit.NSSavePanel.begin(completionHandler:)`.
    #[cfg_attr(
        rydshift,
        rydshift_tool::apple(method = "begin(completionHandler:)", callback = "main")
    )]
    pub fn begin(&self, handler: Box<dyn FnMut(NsApplicationModalResponse)>) {
        let _ = handler;
        match self.absent {}
    }

    /// `AppKit.NSSavePanel.runModal()`.
    #[cfg_attr(rydshift, rydshift_tool::apple(method = "runModal()"))]
    pub fn run_modal(&self) -> NsApplicationModalResponse {
        match self.absent {}
    }

    /// `AppKit.NSSavePanel.init(contentRect:styleMask:backing:defer:)`.
    #[cfg_attr(
        rydshift,
        rydshift_tool::apple(init = "init(contentRect:styleMask:backing:defer:)")
    )]
    pub fn with_content_rect_style_mask_backing_defer(
        main: MainThread,
        content_rect: CgRect,
        style: &NsWindowStyleMask,
        backing_store_type: NsWindowBackingStoreType,
        flag: bool,
    ) -> NsSavePanel {
        let _ = (content_rect, style, backing_store_type, flag);
        main.never()
    }

    /// `AppKit.NSSavePanel.init(contentRect:styleMask:backing:defer:screen:)`.
    #[cfg_attr(
        rydshift,
        rydshift_tool::apple(init = "init(contentRect:styleMask:backing:defer:screen:)")
    )]
    pub fn with_content_rect_style_mask_backing_defer_screen(
        main: MainThread,
        content_rect: CgRect,
        style: &NsWindowStyleMask,
        backing_store_type: NsWindowBackingStoreType,
        flag: bool,
        screen: Option<&NsScreen>,
    ) -> NsSavePanel {
        let _ = (content_rect, style, backing_store_type, flag, screen);
        main.never()
    }

    /// `AppKit.NSSavePanel.init(contentViewController:)`.
    #[cfg_attr(rydshift, rydshift_tool::apple(init = "init(contentViewController:)"))]
    pub fn with_content_view_controller(
        main: MainThread,
        content_view_controller: &NsViewController,
    ) -> NsSavePanel {
        let _ = content_view_controller;
        main.never()
    }

    /// `AppKit.NSSavePanel.init()`.
    #[cfg_attr(rydshift, rydshift_tool::apple(init = "init()"))]
    pub fn new(main: MainThread) -> NsSavePanel {
        main.never()
    }
}
