// AppKit, the Mac's interface.
//
// Written by `tooling/apple/` from the symbol graphs of Xcode build 17F42's SDKs:
// `pixi run generate:apple` writes it again; never edit it.

impl NsView {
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
}

impl NsView {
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

    /// Sets `AppKit.NSView.canDrawSubviewsIntoLayer`.
    #[cfg_attr(
        rydshift,
        rydshift_tool::apple(property = "canDrawSubviewsIntoLayer", set)
    )]
    pub fn set_can_draw_subviews_into_layer(&self, value: bool) {
        let _ = value;
        match self.absent {}
    }

    /// `AppKit.NSView.layoutSubtreeIfNeeded()`.
    #[cfg_attr(rydshift, rydshift_tool::apple(method = "layoutSubtreeIfNeeded()"))]
    pub fn layout_subtree_if_needed(&self) {
        match self.absent {}
    }

    /// `AppKit.NSView.layout()`.
    #[cfg_attr(rydshift, rydshift_tool::apple(method = "layout()"))]
    pub fn layout(&self) {
        match self.absent {}
    }

    /// `AppKit.NSView.needsLayout`.
    #[cfg_attr(rydshift, rydshift_tool::apple(property = "needsLayout"))]
    pub fn needs_layout(&self) -> bool {
        match self.absent {}
    }
}

impl NsView {
    /// Sets `AppKit.NSView.needsLayout`.
    #[cfg_attr(rydshift, rydshift_tool::apple(property = "needsLayout", set))]
    pub fn set_needs_layout(&self, value: bool) {
        let _ = value;
        match self.absent {}
    }

    /// `AppKit.NSView.alphaValue`.
    #[cfg_attr(rydshift, rydshift_tool::apple(property = "alphaValue"))]
    pub fn alpha_value(&self) -> f64 {
        match self.absent {}
    }

    /// Sets `AppKit.NSView.alphaValue`.
    #[cfg_attr(rydshift, rydshift_tool::apple(property = "alphaValue", set))]
    pub fn set_alpha_value(&self, value: f64) {
        let _ = value;
        match self.absent {}
    }

    /// `AppKit.NSView.layerUsesCoreImageFilters`.
    #[cfg_attr(rydshift, rydshift_tool::apple(property = "layerUsesCoreImageFilters"))]
    pub fn layer_uses_core_image_filters(&self) -> bool {
        match self.absent {}
    }

    /// Sets `AppKit.NSView.layerUsesCoreImageFilters`.
    #[cfg_attr(
        rydshift,
        rydshift_tool::apple(property = "layerUsesCoreImageFilters", set)
    )]
    pub fn set_layer_uses_core_image_filters(&self, value: bool) {
        let _ = value;
        match self.absent {}
    }

    /// `AppKit.NSView.shadow`.
    #[cfg_attr(rydshift, rydshift_tool::apple(property = "shadow"))]
    pub fn shadow(&self) -> Option<NsShadow> {
        match self.absent {}
    }

    /// Sets `AppKit.NSView.shadow`.
    #[cfg_attr(rydshift, rydshift_tool::apple(property = "shadow", set))]
    pub fn set_shadow(&self, value: Option<&NsShadow>) {
        let _ = value;
        match self.absent {}
    }

    /// `AppKit.NSView.clipsToBounds`.
    #[cfg_attr(rydshift, rydshift_tool::apple(property = "clipsToBounds"))]
    pub fn clips_to_bounds(&self) -> bool {
        match self.absent {}
    }

    /// Sets `AppKit.NSView.clipsToBounds`.
    #[cfg_attr(rydshift, rydshift_tool::apple(property = "clipsToBounds", set))]
    pub fn set_clips_to_bounds(&self, value: bool) {
        let _ = value;
        match self.absent {}
    }

    /// `AppKit.NSView.postsBoundsChangedNotifications`.
    #[cfg_attr(
        rydshift,
        rydshift_tool::apple(property = "postsBoundsChangedNotifications")
    )]
    pub fn posts_bounds_changed_notifications(&self) -> bool {
        match self.absent {}
    }
}
