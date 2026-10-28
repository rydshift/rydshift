// AppKit, the Mac's interface.
//
// Written by `tooling/apple/` from the symbol graphs of Xcode build 17F42's SDKs:
// `pixi run generate:apple` writes it again; never edit it.

impl NsWindow {
    /// `AppKit.NSWindow.isResizable`.
    #[cfg_attr(rydshift, rydshift_tool::apple(property = "isResizable"))]
    pub fn is_resizable(&self) -> bool {
        match self.absent {}
    }

    /// `AppKit.NSWindow.isZoomable`.
    #[cfg_attr(rydshift, rydshift_tool::apple(property = "isZoomable"))]
    pub fn is_zoomable(&self) -> bool {
        match self.absent {}
    }

    /// `AppKit.NSWindow.orderedIndex`.
    #[cfg_attr(rydshift, rydshift_tool::apple(property = "orderedIndex"))]
    pub fn ordered_index(&self) -> isize {
        match self.absent {}
    }

    /// Sets `AppKit.NSWindow.orderedIndex`.
    #[cfg_attr(rydshift, rydshift_tool::apple(property = "orderedIndex", set))]
    pub fn set_ordered_index(&self, value: isize) {
        let _ = value;
        match self.absent {}
    }

    /// `AppKit.NSWindow.setIsMiniaturized(_:)`.
    #[cfg_attr(rydshift, rydshift_tool::apple(method = "setIsMiniaturized(_:)"))]
    pub fn set_is_miniaturized(&self, flag: bool) {
        let _ = flag;
        match self.absent {}
    }

    /// `AppKit.NSWindow.setIsVisible(_:)`.
    #[cfg_attr(rydshift, rydshift_tool::apple(method = "setIsVisible(_:)"))]
    pub fn set_is_visible(&self, flag: bool) {
        let _ = flag;
        match self.absent {}
    }

    /// `AppKit.NSWindow.setIsZoomed(_:)`.
    #[cfg_attr(rydshift, rydshift_tool::apple(method = "setIsZoomed(_:)"))]
    pub fn set_is_zoomed(&self, flag: bool) {
        let _ = flag;
        match self.absent {}
    }

    /// `AppKit.NSWindow.isRestorable`.
    #[cfg_attr(rydshift, rydshift_tool::apple(property = "isRestorable"))]
    pub fn is_restorable(&self) -> bool {
        match self.absent {}
    }

    /// Sets `AppKit.NSWindow.isRestorable`.
    #[cfg_attr(rydshift, rydshift_tool::apple(property = "isRestorable", set))]
    pub fn set_is_restorable(&self, value: bool) {
        let _ = value;
        match self.absent {}
    }

    /// `AppKit.NSWindow.disableSnapshotRestoration()`.
    #[cfg_attr(
        rydshift,
        rydshift_tool::apple(method = "disableSnapshotRestoration()")
    )]
    pub fn disable_snapshot_restoration(&self) {
        match self.absent {}
    }
}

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
        style: NsWindowStyleMask,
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
        style: NsWindowStyleMask,
    ) -> CgRect {
        let _ = (f_rect, style);
        main.never()
    }

    /// `AppKit.NSWindow.minFrameWidth(withTitle:styleMask:)`.
    #[cfg_attr(
        rydshift,
        rydshift_tool::apple(static_method = "minFrameWidth(withTitle:styleMask:)")
    )]
    pub fn min_frame_width(main: MainThread, title: &str, style: NsWindowStyleMask) -> f64 {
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
        style: NsWindowStyleMask,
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
        style: NsWindowStyleMask,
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
