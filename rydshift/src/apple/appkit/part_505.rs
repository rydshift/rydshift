// AppKit, the Mac's interface.
//
// Written by `tooling/apple/` from the symbol graphs of Xcode build 17F42's SDKs:
// `pixi run generate:apple` writes it again; never edit it.

impl NsView {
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
}

impl NsView {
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

    /// `AppKit.NSView.userInterfaceLayoutDirection`.
    #[cfg_attr(
        rydshift,
        rydshift_tool::apple(property = "userInterfaceLayoutDirection")
    )]
    pub fn user_interface_layout_direction(&self) -> NsUserInterfaceLayoutDirection {
        match self.absent {}
    }

    /// Sets `AppKit.NSView.userInterfaceLayoutDirection`.
    #[cfg_attr(
        rydshift,
        rydshift_tool::apple(property = "userInterfaceLayoutDirection", set)
    )]
    pub fn set_user_interface_layout_direction(&self, value: NsUserInterfaceLayoutDirection) {
        let _ = value;
        match self.absent {}
    }

    /// `AppKit.NSView.prepareForReuse()`.
    #[cfg_attr(rydshift, rydshift_tool::apple(method = "prepareForReuse()"))]
    pub fn prepare_for_reuse(&self) {
        match self.absent {}
    }

    /// `AppKit.NSView.isCompatibleWithResponsiveScrolling`.
    #[cfg_attr(
        rydshift,
        rydshift_tool::apple(static_property = "isCompatibleWithResponsiveScrolling")
    )]
    pub fn is_compatible_with_responsive_scrolling(main: MainThread) -> bool {
        main.never()
    }
}

impl NsView {
    /// `AppKit.NSView.prepareContent(in:)`.
    #[cfg_attr(rydshift, rydshift_tool::apple(method = "prepareContent(in:)"))]
    pub fn prepare_content(&self, rect: CgRect) {
        let _ = rect;
        match self.absent {}
    }

    /// `AppKit.NSView.preparedContentRect`.
    #[cfg_attr(rydshift, rydshift_tool::apple(property = "preparedContentRect"))]
    pub fn prepared_content_rect(&self) -> CgRect {
        match self.absent {}
    }

    /// Sets `AppKit.NSView.preparedContentRect`.
    #[cfg_attr(rydshift, rydshift_tool::apple(property = "preparedContentRect", set))]
    pub fn set_prepared_content_rect(&self, value: CgRect) {
        let _ = value;
        match self.absent {}
    }

    /// `AppKit.NSView.allowsVibrancy`.
    #[cfg_attr(rydshift, rydshift_tool::apple(property = "allowsVibrancy"))]
    pub fn allows_vibrancy(&self) -> bool {
        match self.absent {}
    }

    /// `AppKit.NSView.viewDidChangeEffectiveAppearance()`.
    #[cfg_attr(
        rydshift,
        rydshift_tool::apple(method = "viewDidChangeEffectiveAppearance()")
    )]
    pub fn view_did_change_effective_appearance(&self) {
        match self.absent {}
    }

    /// `AppKit.NSView.nextKeyView`.
    #[cfg_attr(rydshift, rydshift_tool::apple(property = "nextKeyView"))]
    pub fn next_key_view(&self) -> Option<NsView> {
        match self.absent {}
    }

    /// Sets `AppKit.NSView.nextKeyView`.
    #[cfg_attr(rydshift, rydshift_tool::apple(property = "nextKeyView", set))]
    pub fn set_next_key_view(&self, value: Option<&NsView>) {
        let _ = value;
        match self.absent {}
    }

    /// `AppKit.NSView.previousKeyView`.
    #[cfg_attr(rydshift, rydshift_tool::apple(property = "previousKeyView"))]
    pub fn previous_key_view(&self) -> Option<NsView> {
        match self.absent {}
    }

    /// `AppKit.NSView.nextValidKeyView`.
    #[cfg_attr(rydshift, rydshift_tool::apple(property = "nextValidKeyView"))]
    pub fn next_valid_key_view(&self) -> Option<NsView> {
        match self.absent {}
    }

    /// `AppKit.NSView.previousValidKeyView`.
    #[cfg_attr(rydshift, rydshift_tool::apple(property = "previousValidKeyView"))]
    pub fn previous_valid_key_view(&self) -> Option<NsView> {
        match self.absent {}
    }
}
