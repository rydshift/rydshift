// AppKit, the Mac's interface.
//
// Written by `tooling/apple/` from the symbol graphs of Xcode build 17F42's SDKs:
// `pixi run generate:apple` writes it again; never edit it.

impl NsSavePanel {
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
}

impl NsSavePanel {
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
        style: NsWindowStyleMask,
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
        style: NsWindowStyleMask,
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

/// `AppKit.NSScreen`.
#[cfg_attr(rydshift, rydshift_tool::apple(class = "AppKit.NSScreen"))]
pub struct NsScreen {
    pub(crate) absent: Absent,
}

impl Clone for NsScreen {
    #[cfg_attr(rydshift, rydshift_tool::apple(identity))]
    fn clone(&self) -> Self {
        match self.absent {}
    }
}

impl NsScreen {
    /// The value as a `ObjectiveC.NSObject`, a class it descends from.
    #[cfg_attr(rydshift, rydshift_tool::apple(upcast))]
    pub fn as_ns_object(&self) -> NsObject {
        match self.absent {}
    }

    /// The value, where `object` is a `AppKit.NSScreen`.
    #[cfg_attr(rydshift, rydshift_tool::apple(downcast))]
    pub fn downcast(object: &NsObject) -> Option<NsScreen> {
        let _ = object;
        None
    }

    /// Whether `other` is the same object.
    #[cfg_attr(rydshift, rydshift_tool::apple(identical))]
    pub fn identical(&self, other: &NsScreen) -> bool {
        let _ = other;
        match self.absent {}
    }
}
