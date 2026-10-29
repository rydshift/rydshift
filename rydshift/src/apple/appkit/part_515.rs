// AppKit, the Mac's interface.
//
// Written by `tooling/apple/` from the symbol graphs of Xcode build 17F42's SDKs:
// `pixi run generate:apple` writes it again; never edit it.

impl NsView {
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
}

impl NsView {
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

    /// `AppKit.NSView.draw(_:)`.
    #[cfg_attr(rydshift, rydshift_tool::apple(method = "draw(_:)"))]
    pub fn draw(&self, dirty_rect: CgRect) {
        let _ = dirty_rect;
        match self.absent {}
    }

    /// `AppKit.NSView.displayIgnoringOpacity(_:in:)`.
    #[cfg_attr(
        rydshift,
        rydshift_tool::apple(method = "displayIgnoringOpacity(_:in:)")
    )]
    pub fn display_ignoring_opacity_in(&self, rect: CgRect, context: &NsGraphicsContext) {
        let _ = (rect, context);
        match self.absent {}
    }

    /// `AppKit.NSView.bitmapImageRepForCachingDisplay(in:)`.
    #[cfg_attr(
        rydshift,
        rydshift_tool::apple(method = "bitmapImageRepForCachingDisplay(in:)")
    )]
    pub fn bitmap_image_rep_for_caching_display(&self, rect: CgRect) -> Option<NsBitmapImageRep> {
        let _ = rect;
        match self.absent {}
    }

    /// `AppKit.NSView.cacheDisplay(in:to:)`.
    #[cfg_attr(rydshift, rydshift_tool::apple(method = "cacheDisplay(in:to:)"))]
    pub fn cache_display(&self, rect: CgRect, bitmap_image_rep: &NsBitmapImageRep) {
        let _ = (rect, bitmap_image_rep);
        match self.absent {}
    }
}

impl NsView {
    /// `AppKit.NSView.viewWillDraw()`.
    #[cfg_attr(rydshift, rydshift_tool::apple(method = "viewWillDraw()"))]
    pub fn view_will_draw(&self) {
        match self.absent {}
    }

    /// `AppKit.NSView.scroll(_:)`.
    #[cfg_attr(rydshift, rydshift_tool::apple(method = "scroll(_:)"))]
    pub fn scroll(&self, point: CgPoint) {
        let _ = point;
        match self.absent {}
    }

    /// `AppKit.NSView.scrollToVisible(_:)`.
    #[cfg_attr(rydshift, rydshift_tool::apple(method = "scrollToVisible(_:)"))]
    pub fn scroll_to_visible(&self, rect: CgRect) -> bool {
        let _ = rect;
        match self.absent {}
    }

    /// `AppKit.NSView.autoscroll(with:)`.
    #[cfg_attr(rydshift, rydshift_tool::apple(method = "autoscroll(with:)"))]
    pub fn autoscroll(&self, event: &NsEvent) -> bool {
        let _ = event;
        match self.absent {}
    }

    /// `AppKit.NSView.adjustScroll(_:)`.
    #[cfg_attr(rydshift, rydshift_tool::apple(method = "adjustScroll(_:)"))]
    pub fn adjust_scroll(&self, new_visible: CgRect) -> CgRect {
        let _ = new_visible;
        match self.absent {}
    }

    /// `AppKit.NSView.translateRectsNeedingDisplay(in:by:)`.
    #[cfg_attr(
        rydshift,
        rydshift_tool::apple(method = "translateRectsNeedingDisplay(in:by:)")
    )]
    pub fn translate_rects_needing_display(&self, clip_rect: CgRect, delta: CgSize) {
        let _ = (clip_rect, delta);
        match self.absent {}
    }

    /// `AppKit.NSView.hitTest(_:)`.
    #[cfg_attr(rydshift, rydshift_tool::apple(method = "hitTest(_:)"))]
    pub fn hit_test(&self, point: CgPoint) -> Option<NsView> {
        let _ = point;
        match self.absent {}
    }

    /// `AppKit.NSView.isMousePoint(_:in:)`.
    #[cfg_attr(rydshift, rydshift_tool::apple(method = "isMousePoint(_:in:)"))]
    pub fn is_mouse_point(&self, point: CgPoint, rect: CgRect) -> bool {
        let _ = (point, rect);
        match self.absent {}
    }

    /// `AppKit.NSView.viewWithTag(_:)`.
    #[cfg_attr(rydshift, rydshift_tool::apple(method = "viewWithTag(_:)"))]
    pub fn view_with_tag(&self, tag: isize) -> Option<NsView> {
        let _ = tag;
        match self.absent {}
    }

    /// `AppKit.NSView.tag`.
    #[cfg_attr(rydshift, rydshift_tool::apple(property = "tag"))]
    pub fn tag(&self) -> isize {
        match self.absent {}
    }
}
