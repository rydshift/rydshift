// AppKit, the Mac's interface.
//
// Written by `tooling/apple/` from the symbol graphs of Xcode build 17F42's SDKs:
// `pixi run generate:apple` writes it again; never edit it.

impl NsView {
    /// `AppKit.NSView.convert(_:to:)`.
    #[cfg_attr(rydshift, rydshift_tool::apple(method = "convert(_:to:)"))]
    pub fn convert_to_cg_size(&self, size: CgSize, view: Option<&NsView>) -> CgSize {
        let _ = (size, view);
        match self.absent {}
    }

    /// `AppKit.NSView.convert(_:from:)`.
    #[cfg_attr(rydshift, rydshift_tool::apple(method = "convert(_:from:)"))]
    pub fn convert_from_cg_rect(&self, rect: CgRect, view: Option<&NsView>) -> CgRect {
        let _ = (rect, view);
        match self.absent {}
    }

    /// `AppKit.NSView.convert(_:to:)`.
    #[cfg_attr(rydshift, rydshift_tool::apple(method = "convert(_:to:)"))]
    pub fn convert_to_cg_rect(&self, rect: CgRect, view: Option<&NsView>) -> CgRect {
        let _ = (rect, view);
        match self.absent {}
    }

    /// `AppKit.NSView.centerScanRect(_:)`.
    #[cfg_attr(rydshift, rydshift_tool::apple(method = "centerScanRect(_:)"))]
    pub fn center_scan_rect(&self, rect: CgRect) -> CgRect {
        let _ = rect;
        match self.absent {}
    }

    /// `AppKit.NSView.convertToBacking(_:)`.
    #[cfg_attr(rydshift, rydshift_tool::apple(method = "convertToBacking(_:)"))]
    pub fn convert_to_backing_cg_point(&self, point: CgPoint) -> CgPoint {
        let _ = point;
        match self.absent {}
    }

    /// `AppKit.NSView.convertFromBacking(_:)`.
    #[cfg_attr(rydshift, rydshift_tool::apple(method = "convertFromBacking(_:)"))]
    pub fn convert_from_backing_cg_point(&self, point: CgPoint) -> CgPoint {
        let _ = point;
        match self.absent {}
    }

    /// `AppKit.NSView.convertToBacking(_:)`.
    #[cfg_attr(rydshift, rydshift_tool::apple(method = "convertToBacking(_:)"))]
    pub fn convert_to_backing_cg_size(&self, size: CgSize) -> CgSize {
        let _ = size;
        match self.absent {}
    }

    /// `AppKit.NSView.convertFromBacking(_:)`.
    #[cfg_attr(rydshift, rydshift_tool::apple(method = "convertFromBacking(_:)"))]
    pub fn convert_from_backing_cg_size(&self, size: CgSize) -> CgSize {
        let _ = size;
        match self.absent {}
    }

    /// `AppKit.NSView.convertToBacking(_:)`.
    #[cfg_attr(rydshift, rydshift_tool::apple(method = "convertToBacking(_:)"))]
    pub fn convert_to_backing_cg_rect(&self, rect: CgRect) -> CgRect {
        let _ = rect;
        match self.absent {}
    }

    /// `AppKit.NSView.convertFromBacking(_:)`.
    #[cfg_attr(rydshift, rydshift_tool::apple(method = "convertFromBacking(_:)"))]
    pub fn convert_from_backing_cg_rect(&self, rect: CgRect) -> CgRect {
        let _ = rect;
        match self.absent {}
    }
}

impl NsView {
    /// `AppKit.NSView.convertToLayer(_:)`.
    #[cfg_attr(rydshift, rydshift_tool::apple(method = "convertToLayer(_:)"))]
    pub fn convert_to_layer_cg_point(&self, point: CgPoint) -> CgPoint {
        let _ = point;
        match self.absent {}
    }

    /// `AppKit.NSView.convertFromLayer(_:)`.
    #[cfg_attr(rydshift, rydshift_tool::apple(method = "convertFromLayer(_:)"))]
    pub fn convert_from_layer_cg_point(&self, point: CgPoint) -> CgPoint {
        let _ = point;
        match self.absent {}
    }

    /// `AppKit.NSView.convertToLayer(_:)`.
    #[cfg_attr(rydshift, rydshift_tool::apple(method = "convertToLayer(_:)"))]
    pub fn convert_to_layer_cg_size(&self, size: CgSize) -> CgSize {
        let _ = size;
        match self.absent {}
    }

    /// `AppKit.NSView.convertFromLayer(_:)`.
    #[cfg_attr(rydshift, rydshift_tool::apple(method = "convertFromLayer(_:)"))]
    pub fn convert_from_layer_cg_size(&self, size: CgSize) -> CgSize {
        let _ = size;
        match self.absent {}
    }

    /// `AppKit.NSView.convertToLayer(_:)`.
    #[cfg_attr(rydshift, rydshift_tool::apple(method = "convertToLayer(_:)"))]
    pub fn convert_to_layer_cg_rect(&self, rect: CgRect) -> CgRect {
        let _ = rect;
        match self.absent {}
    }

    /// `AppKit.NSView.convertFromLayer(_:)`.
    #[cfg_attr(rydshift, rydshift_tool::apple(method = "convertFromLayer(_:)"))]
    pub fn convert_from_layer_cg_rect(&self, rect: CgRect) -> CgRect {
        let _ = rect;
        match self.absent {}
    }

    /// `AppKit.NSView.canDrawConcurrently`.
    #[cfg_attr(rydshift, rydshift_tool::apple(property = "canDrawConcurrently"))]
    pub fn can_draw_concurrently(&self) -> bool {
        match self.absent {}
    }

    /// Sets `AppKit.NSView.canDrawConcurrently`.
    #[cfg_attr(rydshift, rydshift_tool::apple(property = "canDrawConcurrently", set))]
    pub fn set_can_draw_concurrently(&self, value: bool) {
        let _ = value;
        match self.absent {}
    }

    /// `AppKit.NSView.setNeedsDisplay(_:)`.
    #[cfg_attr(rydshift, rydshift_tool::apple(method = "setNeedsDisplay(_:)"))]
    pub fn set_needs_display_cg_rect(&self, invalid_rect: CgRect) {
        let _ = invalid_rect;
        match self.absent {}
    }

    /// `AppKit.NSView.needsDisplay`.
    #[cfg_attr(rydshift, rydshift_tool::apple(property = "needsDisplay"))]
    pub fn needs_display(&self) -> bool {
        match self.absent {}
    }
}

impl NsView {
    /// Sets `AppKit.NSView.needsDisplay`.
    #[cfg_attr(rydshift, rydshift_tool::apple(property = "needsDisplay", set))]
    pub fn set_needs_display_bool(&self, value: bool) {
        let _ = value;
        match self.absent {}
    }

    /// `AppKit.NSView.focusView`.
    #[cfg_attr(rydshift, rydshift_tool::apple(static_property = "focusView"))]
    pub fn focus_view(main: MainThread) -> Option<NsView> {
        main.never()
    }

    /// `AppKit.NSView.visibleRect`.
    #[cfg_attr(rydshift, rydshift_tool::apple(property = "visibleRect"))]
    pub fn visible_rect(&self) -> CgRect {
        match self.absent {}
    }

    /// `AppKit.NSView.display()`.
    #[cfg_attr(rydshift, rydshift_tool::apple(method = "display()"))]
    pub fn display(&self) {
        match self.absent {}
    }

    /// `AppKit.NSView.displayIfNeeded()`.
    #[cfg_attr(rydshift, rydshift_tool::apple(method = "displayIfNeeded()"))]
    pub fn display_if_needed(&self) {
        match self.absent {}
    }

    /// `AppKit.NSView.displayIfNeededIgnoringOpacity()`.
    #[cfg_attr(
        rydshift,
        rydshift_tool::apple(method = "displayIfNeededIgnoringOpacity()")
    )]
    pub fn display_if_needed_ignoring_opacity(&self) {
        match self.absent {}
    }

    /// `AppKit.NSView.display(_:)`.
    #[cfg_attr(rydshift, rydshift_tool::apple(method = "display(_:)"))]
    pub fn display_cg_rect(&self, rect: CgRect) {
        let _ = rect;
        match self.absent {}
    }

    /// `AppKit.NSView.displayIfNeeded(_:)`.
    #[cfg_attr(rydshift, rydshift_tool::apple(method = "displayIfNeeded(_:)"))]
    pub fn display_if_needed_cg_rect(&self, rect: CgRect) {
        let _ = rect;
        match self.absent {}
    }

    /// `AppKit.NSView.displayIgnoringOpacity(_:)`.
    #[cfg_attr(rydshift, rydshift_tool::apple(method = "displayIgnoringOpacity(_:)"))]
    pub fn display_ignoring_opacity(&self, rect: CgRect) {
        let _ = rect;
        match self.absent {}
    }

    /// `AppKit.NSView.displayIfNeededIgnoringOpacity(_:)`.
    #[cfg_attr(
        rydshift,
        rydshift_tool::apple(method = "displayIfNeededIgnoringOpacity(_:)")
    )]
    pub fn display_if_needed_ignoring_opacity_cg_rect(&self, rect: CgRect) {
        let _ = rect;
        match self.absent {}
    }
}
