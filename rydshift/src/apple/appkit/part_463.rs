// AppKit, the Mac's interface.
//
// Written by `tooling/apple/` from the symbol graphs of Xcode build 17F42's SDKs:
// `pixi run generate:apple` writes it again; never edit it.

impl NsView {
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
}

impl NsView {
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

    /// `AppKit.NSView.performKeyEquivalent(with:)`.
    #[cfg_attr(rydshift, rydshift_tool::apple(method = "performKeyEquivalent(with:)"))]
    pub fn perform_key_equivalent(&self, event: &NsEvent) -> bool {
        let _ = event;
        match self.absent {}
    }

    /// `AppKit.NSView.acceptsFirstMouse(for:)`.
    #[cfg_attr(rydshift, rydshift_tool::apple(method = "acceptsFirstMouse(for:)"))]
    pub fn accepts_first_mouse(&self, event: Option<&NsEvent>) -> bool {
        let _ = event;
        match self.absent {}
    }

    /// `AppKit.NSView.shouldDelayWindowOrdering(for:)`.
    #[cfg_attr(
        rydshift,
        rydshift_tool::apple(method = "shouldDelayWindowOrdering(for:)")
    )]
    pub fn should_delay_window_ordering(&self, event: &NsEvent) -> bool {
        let _ = event;
        match self.absent {}
    }

    /// `AppKit.NSView.needsPanelToBecomeKey`.
    #[cfg_attr(rydshift, rydshift_tool::apple(property = "needsPanelToBecomeKey"))]
    pub fn needs_panel_to_become_key(&self) -> bool {
        match self.absent {}
    }

    /// `AppKit.NSView.mouseDownCanMoveWindow`.
    #[cfg_attr(rydshift, rydshift_tool::apple(property = "mouseDownCanMoveWindow"))]
    pub fn mouse_down_can_move_window(&self) -> bool {
        match self.absent {}
    }

    /// `AppKit.NSView.wantsRestingTouches`.
    #[cfg_attr(rydshift, rydshift_tool::apple(property = "wantsRestingTouches"))]
    pub fn wants_resting_touches(&self) -> bool {
        match self.absent {}
    }
}

impl NsView {
    /// Sets `AppKit.NSView.wantsRestingTouches`.
    #[cfg_attr(rydshift, rydshift_tool::apple(property = "wantsRestingTouches", set))]
    pub fn set_wants_resting_touches(&self, value: bool) {
        let _ = value;
        match self.absent {}
    }

    /// `AppKit.NSView.layerContentsRedrawPolicy`.
    #[cfg_attr(rydshift, rydshift_tool::apple(property = "layerContentsRedrawPolicy"))]
    pub fn layer_contents_redraw_policy(&self) -> NsViewLayerContentsRedrawPolicy {
        match self.absent {}
    }

    /// Sets `AppKit.NSView.layerContentsRedrawPolicy`.
    #[cfg_attr(
        rydshift,
        rydshift_tool::apple(property = "layerContentsRedrawPolicy", set)
    )]
    pub fn set_layer_contents_redraw_policy(&self, value: NsViewLayerContentsRedrawPolicy) {
        let _ = value;
        match self.absent {}
    }

    /// `AppKit.NSView.layerContentsPlacement`.
    #[cfg_attr(rydshift, rydshift_tool::apple(property = "layerContentsPlacement"))]
    pub fn layer_contents_placement(&self) -> NsViewLayerContentsPlacement {
        match self.absent {}
    }

    /// Sets `AppKit.NSView.layerContentsPlacement`.
    #[cfg_attr(
        rydshift,
        rydshift_tool::apple(property = "layerContentsPlacement", set)
    )]
    pub fn set_layer_contents_placement(&self, value: NsViewLayerContentsPlacement) {
        let _ = value;
        match self.absent {}
    }

    /// `AppKit.NSView.wantsLayer`.
    #[cfg_attr(rydshift, rydshift_tool::apple(property = "wantsLayer"))]
    pub fn wants_layer(&self) -> bool {
        match self.absent {}
    }

    /// Sets `AppKit.NSView.wantsLayer`.
    #[cfg_attr(rydshift, rydshift_tool::apple(property = "wantsLayer", set))]
    pub fn set_wants_layer(&self, value: bool) {
        let _ = value;
        match self.absent {}
    }

    /// `AppKit.NSView.wantsUpdateLayer`.
    #[cfg_attr(rydshift, rydshift_tool::apple(property = "wantsUpdateLayer"))]
    pub fn wants_update_layer(&self) -> bool {
        match self.absent {}
    }

    /// `AppKit.NSView.updateLayer()`.
    #[cfg_attr(rydshift, rydshift_tool::apple(method = "updateLayer()"))]
    pub fn update_layer(&self) {
        match self.absent {}
    }

    /// `AppKit.NSView.canDrawSubviewsIntoLayer`.
    #[cfg_attr(rydshift, rydshift_tool::apple(property = "canDrawSubviewsIntoLayer"))]
    pub fn can_draw_subviews_into_layer(&self) -> bool {
        match self.absent {}
    }
}
