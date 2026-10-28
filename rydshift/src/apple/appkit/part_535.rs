// AppKit, the Mac's interface.
//
// Written by `tooling/apple/` from the symbol graphs of Xcode build 17F42's SDKs:
// `pixi run generate:apple` writes it again; never edit it.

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

impl NsWindow {
    /// `AppKit.NSWindow.animationBehavior`.
    #[cfg_attr(rydshift, rydshift_tool::apple(property = "animationBehavior"))]
    pub fn animation_behavior(&self) -> NsWindowAnimationBehavior {
        match self.absent {}
    }

    /// Sets `AppKit.NSWindow.animationBehavior`.
    #[cfg_attr(rydshift, rydshift_tool::apple(property = "animationBehavior", set))]
    pub fn set_animation_behavior(&self, value: NsWindowAnimationBehavior) {
        let _ = value;
        match self.absent {}
    }

    /// `AppKit.NSWindow.isOnActiveSpace`.
    #[cfg_attr(rydshift, rydshift_tool::apple(property = "isOnActiveSpace"))]
    pub fn is_on_active_space(&self) -> bool {
        match self.absent {}
    }

    /// `AppKit.NSWindow.toggleFullScreen(_:)`.
    #[cfg_attr(rydshift, rydshift_tool::apple(method = "toggleFullScreen(_:)"))]
    pub fn toggle_full_screen(&self, sender: Option<&NsObject>) {
        let _ = sender;
        match self.absent {}
    }

    /// `AppKit.NSWindow.minSize`.
    #[cfg_attr(rydshift, rydshift_tool::apple(property = "minSize"))]
    pub fn min_size(&self) -> CgSize {
        match self.absent {}
    }

    /// Sets `AppKit.NSWindow.minSize`.
    #[cfg_attr(rydshift, rydshift_tool::apple(property = "minSize", set))]
    pub fn set_min_size(&self, value: CgSize) {
        let _ = value;
        match self.absent {}
    }

    /// `AppKit.NSWindow.maxSize`.
    #[cfg_attr(rydshift, rydshift_tool::apple(property = "maxSize"))]
    pub fn max_size(&self) -> CgSize {
        match self.absent {}
    }

    /// Sets `AppKit.NSWindow.maxSize`.
    #[cfg_attr(rydshift, rydshift_tool::apple(property = "maxSize", set))]
    pub fn set_max_size(&self, value: CgSize) {
        let _ = value;
        match self.absent {}
    }

    /// `AppKit.NSWindow.contentMinSize`.
    #[cfg_attr(rydshift, rydshift_tool::apple(property = "contentMinSize"))]
    pub fn content_min_size(&self) -> CgSize {
        match self.absent {}
    }

    /// Sets `AppKit.NSWindow.contentMinSize`.
    #[cfg_attr(rydshift, rydshift_tool::apple(property = "contentMinSize", set))]
    pub fn set_content_min_size(&self, value: CgSize) {
        let _ = value;
        match self.absent {}
    }
}

impl NsWindow {
    /// `AppKit.NSWindow.contentMaxSize`.
    #[cfg_attr(rydshift, rydshift_tool::apple(property = "contentMaxSize"))]
    pub fn content_max_size(&self) -> CgSize {
        match self.absent {}
    }

    /// Sets `AppKit.NSWindow.contentMaxSize`.
    #[cfg_attr(rydshift, rydshift_tool::apple(property = "contentMaxSize", set))]
    pub fn set_content_max_size(&self, value: CgSize) {
        let _ = value;
        match self.absent {}
    }

    /// `AppKit.NSWindow.minFullScreenContentSize`.
    #[cfg_attr(rydshift, rydshift_tool::apple(property = "minFullScreenContentSize"))]
    pub fn min_full_screen_content_size(&self) -> CgSize {
        match self.absent {}
    }

    /// Sets `AppKit.NSWindow.minFullScreenContentSize`.
    #[cfg_attr(
        rydshift,
        rydshift_tool::apple(property = "minFullScreenContentSize", set)
    )]
    pub fn set_min_full_screen_content_size(&self, value: CgSize) {
        let _ = value;
        match self.absent {}
    }

    /// `AppKit.NSWindow.maxFullScreenContentSize`.
    #[cfg_attr(rydshift, rydshift_tool::apple(property = "maxFullScreenContentSize"))]
    pub fn max_full_screen_content_size(&self) -> CgSize {
        match self.absent {}
    }

    /// Sets `AppKit.NSWindow.maxFullScreenContentSize`.
    #[cfg_attr(
        rydshift,
        rydshift_tool::apple(property = "maxFullScreenContentSize", set)
    )]
    pub fn set_max_full_screen_content_size(&self, value: CgSize) {
        let _ = value;
        match self.absent {}
    }

    /// `AppKit.NSWindow.windowController`.
    #[cfg_attr(rydshift, rydshift_tool::apple(property = "windowController"))]
    pub fn window_controller(&self) -> Option<NsWindowController> {
        match self.absent {}
    }

    /// Sets `AppKit.NSWindow.windowController`.
    #[cfg_attr(rydshift, rydshift_tool::apple(property = "windowController", set))]
    pub fn set_window_controller(&self, value: Option<&NsWindowController>) {
        let _ = value;
        match self.absent {}
    }

    /// `AppKit.NSWindow.endSheet(_:)`.
    #[cfg_attr(rydshift, rydshift_tool::apple(method = "endSheet(_:)"))]
    pub fn end_sheet(&self, sheet_window: &NsWindow) {
        let _ = sheet_window;
        match self.absent {}
    }

    /// `AppKit.NSWindow.endSheet(_:returnCode:)`.
    #[cfg_attr(rydshift, rydshift_tool::apple(method = "endSheet(_:returnCode:)"))]
    pub fn end_sheet_return_code(
        &self,
        sheet_window: &NsWindow,
        return_code: &NsApplicationModalResponse,
    ) {
        let _ = (sheet_window, return_code);
        match self.absent {}
    }
}
