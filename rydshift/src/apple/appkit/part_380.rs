// AppKit, the Mac's interface.
//
// Written by `tooling/apple/` from the symbol graphs of Xcode build 17F42's SDKs:
// `pixi run generate:apple` writes it again; never edit it.

impl NsView {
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
}

impl NsView {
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

    /// Sets `AppKit.NSView.postsBoundsChangedNotifications`.
    #[cfg_attr(
        rydshift,
        rydshift_tool::apple(property = "postsBoundsChangedNotifications", set)
    )]
    pub fn set_posts_bounds_changed_notifications(&self, value: bool) {
        let _ = value;
        match self.absent {}
    }

    /// `AppKit.NSView.enclosingScrollView`.
    #[cfg_attr(rydshift, rydshift_tool::apple(property = "enclosingScrollView"))]
    pub fn enclosing_scroll_view(&self) -> Option<NsScrollView> {
        match self.absent {}
    }

    /// `AppKit.NSView.menu(for:)`.
    #[cfg_attr(rydshift, rydshift_tool::apple(method = "menu(for:)"))]
    pub fn menu(&self, event: &NsEvent) -> Option<NsMenu> {
        let _ = event;
        match self.absent {}
    }

    /// `AppKit.NSView.defaultMenu`.
    #[cfg_attr(rydshift, rydshift_tool::apple(static_property = "defaultMenu"))]
    pub fn default_menu(main: MainThread) -> Option<NsMenu> {
        main.never()
    }

    /// `AppKit.NSView.willOpenMenu(_:with:)`.
    #[cfg_attr(rydshift, rydshift_tool::apple(method = "willOpenMenu(_:with:)"))]
    pub fn will_open_menu(&self, menu: &NsMenu, event: &NsEvent) {
        let _ = (menu, event);
        match self.absent {}
    }

    /// `AppKit.NSView.didCloseMenu(_:with:)`.
    #[cfg_attr(rydshift, rydshift_tool::apple(method = "didCloseMenu(_:with:)"))]
    pub fn did_close_menu(&self, menu: &NsMenu, event: Option<&NsEvent>) {
        let _ = (menu, event);
        match self.absent {}
    }
}

impl NsView {
    /// `AppKit.NSView.toolTip`.
    #[cfg_attr(rydshift, rydshift_tool::apple(property = "toolTip"))]
    pub fn tool_tip(&self) -> Option<String> {
        match self.absent {}
    }

    /// Sets `AppKit.NSView.toolTip`.
    #[cfg_attr(rydshift, rydshift_tool::apple(property = "toolTip", set))]
    pub fn set_tool_tip(&self, value: Option<&str>) {
        let _ = value;
        match self.absent {}
    }

    /// `AppKit.NSView.removeAllToolTips()`.
    #[cfg_attr(rydshift, rydshift_tool::apple(method = "removeAllToolTips()"))]
    pub fn remove_all_tool_tips(&self) {
        match self.absent {}
    }

    /// `AppKit.NSView.viewWillStartLiveResize()`.
    #[cfg_attr(rydshift, rydshift_tool::apple(method = "viewWillStartLiveResize()"))]
    pub fn view_will_start_live_resize(&self) {
        match self.absent {}
    }

    /// `AppKit.NSView.viewDidEndLiveResize()`.
    #[cfg_attr(rydshift, rydshift_tool::apple(method = "viewDidEndLiveResize()"))]
    pub fn view_did_end_live_resize(&self) {
        match self.absent {}
    }

    /// `AppKit.NSView.inLiveResize`.
    #[cfg_attr(rydshift, rydshift_tool::apple(property = "inLiveResize"))]
    pub fn in_live_resize(&self) -> bool {
        match self.absent {}
    }

    /// `AppKit.NSView.preservesContentDuringLiveResize`.
    #[cfg_attr(
        rydshift,
        rydshift_tool::apple(property = "preservesContentDuringLiveResize")
    )]
    pub fn preserves_content_during_live_resize(&self) -> bool {
        match self.absent {}
    }

    /// `AppKit.NSView.rectPreservedDuringLiveResize`.
    #[cfg_attr(
        rydshift,
        rydshift_tool::apple(property = "rectPreservedDuringLiveResize")
    )]
    pub fn rect_preserved_during_live_resize(&self) -> CgRect {
        match self.absent {}
    }

    /// `AppKit.NSView.inputContext`.
    #[cfg_attr(rydshift, rydshift_tool::apple(property = "inputContext"))]
    pub fn input_context(&self) -> Option<NsTextInputContext> {
        match self.absent {}
    }

    /// `AppKit.NSView.rectForSmartMagnification(at:in:)`.
    #[cfg_attr(
        rydshift,
        rydshift_tool::apple(method = "rectForSmartMagnification(at:in:)")
    )]
    pub fn rect_for_smart_magnification(&self, location: CgPoint, visible_rect: CgRect) -> CgRect {
        let _ = (location, visible_rect);
        match self.absent {}
    }
}
