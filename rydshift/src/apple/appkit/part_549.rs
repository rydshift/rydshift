// AppKit, the Mac's interface.
//
// Written by `tooling/apple/` from the symbol graphs of Xcode build 17F42's SDKs:
// `pixi run generate:apple` writes it again; never edit it.

impl NsWindow {
    /// `AppKit.NSWindow.printWindow(_:)`.
    #[cfg_attr(rydshift, rydshift_tool::apple(method = "printWindow(_:)"))]
    pub fn print_window(&self, sender: Option<&NsObject>) {
        let _ = sender;
        match self.absent {}
    }

    /// `AppKit.NSWindow.allowsToolTipsWhenApplicationIsInactive`.
    #[cfg_attr(
        rydshift,
        rydshift_tool::apple(property = "allowsToolTipsWhenApplicationIsInactive")
    )]
    pub fn allows_tool_tips_when_application_is_inactive(&self) -> bool {
        match self.absent {}
    }

    /// Sets `AppKit.NSWindow.allowsToolTipsWhenApplicationIsInactive`.
    #[cfg_attr(
        rydshift,
        rydshift_tool::apple(property = "allowsToolTipsWhenApplicationIsInactive", set)
    )]
    pub fn set_allows_tool_tips_when_application_is_inactive(&self, value: bool) {
        let _ = value;
        match self.absent {}
    }

    /// `AppKit.NSWindow.backingType`.
    #[cfg_attr(rydshift, rydshift_tool::apple(property = "backingType"))]
    pub fn backing_type(&self) -> NsWindowBackingStoreType {
        match self.absent {}
    }

    /// Sets `AppKit.NSWindow.backingType`.
    #[cfg_attr(rydshift, rydshift_tool::apple(property = "backingType", set))]
    pub fn set_backing_type(&self, value: NsWindowBackingStoreType) {
        let _ = value;
        match self.absent {}
    }

    /// `AppKit.NSWindow.level`.
    #[cfg_attr(rydshift, rydshift_tool::apple(property = "level"))]
    pub fn level(&self) -> NsWindowLevel {
        match self.absent {}
    }

    /// Sets `AppKit.NSWindow.level`.
    #[cfg_attr(rydshift, rydshift_tool::apple(property = "level", set))]
    pub fn set_level(&self, value: &NsWindowLevel) {
        let _ = value;
        match self.absent {}
    }

    /// `AppKit.NSWindow.depthLimit`.
    #[cfg_attr(rydshift, rydshift_tool::apple(property = "depthLimit"))]
    pub fn depth_limit(&self) -> NsWindowDepth {
        match self.absent {}
    }

    /// Sets `AppKit.NSWindow.depthLimit`.
    #[cfg_attr(rydshift, rydshift_tool::apple(property = "depthLimit", set))]
    pub fn set_depth_limit(&self, value: NsWindowDepth) {
        let _ = value;
        match self.absent {}
    }

    /// `AppKit.NSWindow.setDynamicDepthLimit(_:)`.
    #[cfg_attr(rydshift, rydshift_tool::apple(method = "setDynamicDepthLimit(_:)"))]
    pub fn set_dynamic_depth_limit(&self, flag: bool) {
        let _ = flag;
        match self.absent {}
    }
}

impl NsWindow {
    /// `AppKit.NSWindow.hasDynamicDepthLimit`.
    #[cfg_attr(rydshift, rydshift_tool::apple(property = "hasDynamicDepthLimit"))]
    pub fn has_dynamic_depth_limit(&self) -> bool {
        match self.absent {}
    }

    /// `AppKit.NSWindow.screen`.
    #[cfg_attr(rydshift, rydshift_tool::apple(property = "screen"))]
    pub fn screen(&self) -> Option<NsScreen> {
        match self.absent {}
    }

    /// `AppKit.NSWindow.deepestScreen`.
    #[cfg_attr(rydshift, rydshift_tool::apple(property = "deepestScreen"))]
    pub fn deepest_screen(&self) -> Option<NsScreen> {
        match self.absent {}
    }

    /// `AppKit.NSWindow.hasShadow`.
    #[cfg_attr(rydshift, rydshift_tool::apple(property = "hasShadow"))]
    pub fn has_shadow(&self) -> bool {
        match self.absent {}
    }

    /// Sets `AppKit.NSWindow.hasShadow`.
    #[cfg_attr(rydshift, rydshift_tool::apple(property = "hasShadow", set))]
    pub fn set_has_shadow(&self, value: bool) {
        let _ = value;
        match self.absent {}
    }

    /// `AppKit.NSWindow.invalidateShadow()`.
    #[cfg_attr(rydshift, rydshift_tool::apple(method = "invalidateShadow()"))]
    pub fn invalidate_shadow(&self) {
        match self.absent {}
    }

    /// `AppKit.NSWindow.alphaValue`.
    #[cfg_attr(rydshift, rydshift_tool::apple(property = "alphaValue"))]
    pub fn alpha_value(&self) -> f64 {
        match self.absent {}
    }

    /// Sets `AppKit.NSWindow.alphaValue`.
    #[cfg_attr(rydshift, rydshift_tool::apple(property = "alphaValue", set))]
    pub fn set_alpha_value(&self, value: f64) {
        let _ = value;
        match self.absent {}
    }

    /// `AppKit.NSWindow.isOpaque`.
    #[cfg_attr(rydshift, rydshift_tool::apple(property = "isOpaque"))]
    pub fn is_opaque(&self) -> bool {
        match self.absent {}
    }

    /// Sets `AppKit.NSWindow.isOpaque`.
    #[cfg_attr(rydshift, rydshift_tool::apple(property = "isOpaque", set))]
    pub fn set_is_opaque(&self, value: bool) {
        let _ = value;
        match self.absent {}
    }
}

impl NsWindow {
    /// `AppKit.NSWindow.sharingType`.
    #[cfg_attr(rydshift, rydshift_tool::apple(property = "sharingType"))]
    pub fn sharing_type(&self) -> NsWindowSharingType {
        match self.absent {}
    }

    /// Sets `AppKit.NSWindow.sharingType`.
    #[cfg_attr(rydshift, rydshift_tool::apple(property = "sharingType", set))]
    pub fn set_sharing_type(&self, value: NsWindowSharingType) {
        let _ = value;
        match self.absent {}
    }

    /// `AppKit.NSWindow.allowsConcurrentViewDrawing`.
    #[cfg_attr(
        rydshift,
        rydshift_tool::apple(property = "allowsConcurrentViewDrawing")
    )]
    pub fn allows_concurrent_view_drawing(&self) -> bool {
        match self.absent {}
    }

    /// Sets `AppKit.NSWindow.allowsConcurrentViewDrawing`.
    #[cfg_attr(
        rydshift,
        rydshift_tool::apple(property = "allowsConcurrentViewDrawing", set)
    )]
    pub fn set_allows_concurrent_view_drawing(&self, value: bool) {
        let _ = value;
        match self.absent {}
    }

    /// `AppKit.NSWindow.displaysWhenScreenProfileChanges`.
    #[cfg_attr(
        rydshift,
        rydshift_tool::apple(property = "displaysWhenScreenProfileChanges")
    )]
    pub fn displays_when_screen_profile_changes(&self) -> bool {
        match self.absent {}
    }

    /// Sets `AppKit.NSWindow.displaysWhenScreenProfileChanges`.
    #[cfg_attr(
        rydshift,
        rydshift_tool::apple(property = "displaysWhenScreenProfileChanges", set)
    )]
    pub fn set_displays_when_screen_profile_changes(&self, value: bool) {
        let _ = value;
        match self.absent {}
    }

    /// `AppKit.NSWindow.canBecomeVisibleWithoutLogin`.
    #[cfg_attr(
        rydshift,
        rydshift_tool::apple(property = "canBecomeVisibleWithoutLogin")
    )]
    pub fn can_become_visible_without_login(&self) -> bool {
        match self.absent {}
    }

    /// Sets `AppKit.NSWindow.canBecomeVisibleWithoutLogin`.
    #[cfg_attr(
        rydshift,
        rydshift_tool::apple(property = "canBecomeVisibleWithoutLogin", set)
    )]
    pub fn set_can_become_visible_without_login(&self, value: bool) {
        let _ = value;
        match self.absent {}
    }

    /// `AppKit.NSWindow.collectionBehavior`.
    #[cfg_attr(rydshift, rydshift_tool::apple(property = "collectionBehavior"))]
    pub fn collection_behavior(&self) -> NsWindowCollectionBehavior {
        match self.absent {}
    }

    /// Sets `AppKit.NSWindow.collectionBehavior`.
    #[cfg_attr(rydshift, rydshift_tool::apple(property = "collectionBehavior", set))]
    pub fn set_collection_behavior(&self, value: NsWindowCollectionBehavior) {
        let _ = value;
        match self.absent {}
    }
}
