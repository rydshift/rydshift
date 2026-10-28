// AppKit, the Mac's interface.
//
// Written by `tooling/apple/` from the symbol graphs of Xcode build 17F42's SDKs:
// `pixi run generate:apple` writes it again; never edit it.

impl NsWindow {
    /// `AppKit.NSWindow.enableSnapshotRestoration()`.
    #[cfg_attr(rydshift, rydshift_tool::apple(method = "enableSnapshotRestoration()"))]
    pub fn enable_snapshot_restoration(&self) {
        match self.absent {}
    }

    /// `AppKit.NSWindow.frameRect(forContentRect:styleMask:)`.
    #[cfg_attr(
        rydshift,
        rydshift_tool::apple(static_method = "frameRect(forContentRect:styleMask:)")
    )]
    pub fn frame_rect_for_content_rect_style_mask(
        main: MainThread,
        c_rect: CgRect,
        style: &NsWindowStyleMask,
    ) -> CgRect {
        let _ = (c_rect, style);
        main.never()
    }

    /// `AppKit.NSWindow.contentRect(forFrameRect:styleMask:)`.
    #[cfg_attr(
        rydshift,
        rydshift_tool::apple(static_method = "contentRect(forFrameRect:styleMask:)")
    )]
    pub fn content_rect_for_frame_rect_style_mask(
        main: MainThread,
        f_rect: CgRect,
        style: &NsWindowStyleMask,
    ) -> CgRect {
        let _ = (f_rect, style);
        main.never()
    }

    /// `AppKit.NSWindow.minFrameWidth(withTitle:styleMask:)`.
    #[cfg_attr(
        rydshift,
        rydshift_tool::apple(static_method = "minFrameWidth(withTitle:styleMask:)")
    )]
    pub fn min_frame_width(main: MainThread, title: &str, style: &NsWindowStyleMask) -> f64 {
        let _ = (title, style);
        main.never()
    }

    /// `AppKit.NSWindow.defaultDepthLimit`.
    #[cfg_attr(rydshift, rydshift_tool::apple(static_property = "defaultDepthLimit"))]
    pub fn default_depth_limit(main: MainThread) -> NsWindowDepth {
        main.never()
    }

    /// `AppKit.NSWindow.frameRect(forContentRect:)`.
    #[cfg_attr(rydshift, rydshift_tool::apple(method = "frameRect(forContentRect:)"))]
    pub fn frame_rect_for_content_rect(&self, content_rect: CgRect) -> CgRect {
        let _ = content_rect;
        match self.absent {}
    }

    /// `AppKit.NSWindow.contentRect(forFrameRect:)`.
    #[cfg_attr(rydshift, rydshift_tool::apple(method = "contentRect(forFrameRect:)"))]
    pub fn content_rect_for_frame_rect(&self, frame_rect: CgRect) -> CgRect {
        let _ = frame_rect;
        match self.absent {}
    }

    /// `AppKit.NSWindow.init(contentRect:styleMask:backing:defer:)`.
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
    ) -> NsWindow {
        let _ = (content_rect, style, backing_store_type, flag);
        main.never()
    }

    /// `AppKit.NSWindow.init(contentRect:styleMask:backing:defer:screen:)`.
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
    ) -> NsWindow {
        let _ = (content_rect, style, backing_store_type, flag, screen);
        main.never()
    }

    /// `AppKit.NSWindow.title`.
    #[cfg_attr(rydshift, rydshift_tool::apple(property = "title"))]
    pub fn title(&self) -> String {
        match self.absent {}
    }
}

impl NsWindow {
    /// Sets `AppKit.NSWindow.title`.
    #[cfg_attr(rydshift, rydshift_tool::apple(property = "title", set))]
    pub fn set_title(&self, value: &str) {
        let _ = value;
        match self.absent {}
    }

    /// `AppKit.NSWindow.subtitle`.
    #[cfg_attr(rydshift, rydshift_tool::apple(property = "subtitle"))]
    pub fn subtitle(&self) -> String {
        match self.absent {}
    }

    /// Sets `AppKit.NSWindow.subtitle`.
    #[cfg_attr(rydshift, rydshift_tool::apple(property = "subtitle", set))]
    pub fn set_subtitle(&self, value: &str) {
        let _ = value;
        match self.absent {}
    }

    /// `AppKit.NSWindow.titleVisibility`.
    #[cfg_attr(rydshift, rydshift_tool::apple(property = "titleVisibility"))]
    pub fn title_visibility(&self) -> NsWindowTitleVisibility {
        match self.absent {}
    }

    /// Sets `AppKit.NSWindow.titleVisibility`.
    #[cfg_attr(rydshift, rydshift_tool::apple(property = "titleVisibility", set))]
    pub fn set_title_visibility(&self, value: NsWindowTitleVisibility) {
        let _ = value;
        match self.absent {}
    }

    /// `AppKit.NSWindow.titlebarAppearsTransparent`.
    #[cfg_attr(
        rydshift,
        rydshift_tool::apple(property = "titlebarAppearsTransparent")
    )]
    pub fn titlebar_appears_transparent(&self) -> bool {
        match self.absent {}
    }

    /// Sets `AppKit.NSWindow.titlebarAppearsTransparent`.
    #[cfg_attr(
        rydshift,
        rydshift_tool::apple(property = "titlebarAppearsTransparent", set)
    )]
    pub fn set_titlebar_appears_transparent(&self, value: bool) {
        let _ = value;
        match self.absent {}
    }

    /// `AppKit.NSWindow.toolbarStyle`.
    #[cfg_attr(rydshift, rydshift_tool::apple(property = "toolbarStyle"))]
    pub fn toolbar_style(&self) -> NsWindowToolbarStyle {
        match self.absent {}
    }

    /// Sets `AppKit.NSWindow.toolbarStyle`.
    #[cfg_attr(rydshift, rydshift_tool::apple(property = "toolbarStyle", set))]
    pub fn set_toolbar_style(&self, value: NsWindowToolbarStyle) {
        let _ = value;
        match self.absent {}
    }

    /// `AppKit.NSWindow.contentLayoutRect`.
    #[cfg_attr(rydshift, rydshift_tool::apple(property = "contentLayoutRect"))]
    pub fn content_layout_rect(&self) -> CgRect {
        match self.absent {}
    }
}
