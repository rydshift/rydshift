// AppKit, the Mac's interface.
//
// Written by `tooling/apple/` from the symbol graphs of Xcode build 17F42's SDKs:
// `pixi run generate:apple` writes it again; never edit it.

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

impl NsWindow {
    /// `AppKit.NSWindow.sheets`.
    #[cfg_attr(rydshift, rydshift_tool::apple(property = "sheets"))]
    pub fn sheets(&self) -> Vec<NsWindow> {
        match self.absent {}
    }

    /// `AppKit.NSWindow.attachedSheet`.
    #[cfg_attr(rydshift, rydshift_tool::apple(property = "attachedSheet"))]
    pub fn attached_sheet(&self) -> Option<NsWindow> {
        match self.absent {}
    }

    /// `AppKit.NSWindow.isSheet`.
    #[cfg_attr(rydshift, rydshift_tool::apple(property = "isSheet"))]
    pub fn is_sheet(&self) -> bool {
        match self.absent {}
    }

    /// `AppKit.NSWindow.sheetParent`.
    #[cfg_attr(rydshift, rydshift_tool::apple(property = "sheetParent"))]
    pub fn sheet_parent(&self) -> Option<NsWindow> {
        match self.absent {}
    }

    /// `AppKit.NSWindow.standardWindowButton(_:for:)`.
    #[cfg_attr(
        rydshift,
        rydshift_tool::apple(static_method = "standardWindowButton(_:for:)")
    )]
    pub fn standard_window_button_for(
        main: MainThread,
        b: NsWindowButtonType,
        style_mask: NsWindowStyleMask,
    ) -> Option<NsButton> {
        let _ = (b, style_mask);
        main.never()
    }

    /// `AppKit.NSWindow.standardWindowButton(_:)`.
    #[cfg_attr(rydshift, rydshift_tool::apple(method = "standardWindowButton(_:)"))]
    pub fn standard_window_button(&self, b: NsWindowButtonType) -> Option<NsButton> {
        let _ = b;
        match self.absent {}
    }

    /// `AppKit.NSWindow.addChildWindow(_:ordered:)`.
    #[cfg_attr(rydshift, rydshift_tool::apple(method = "addChildWindow(_:ordered:)"))]
    pub fn add_child_window(&self, child_win: &NsWindow, place: NsWindowOrderingMode) {
        let _ = (child_win, place);
        match self.absent {}
    }

    /// `AppKit.NSWindow.removeChildWindow(_:)`.
    #[cfg_attr(rydshift, rydshift_tool::apple(method = "removeChildWindow(_:)"))]
    pub fn remove_child_window(&self, child_win: &NsWindow) {
        let _ = child_win;
        match self.absent {}
    }

    /// `AppKit.NSWindow.childWindows`.
    #[cfg_attr(rydshift, rydshift_tool::apple(property = "childWindows"))]
    pub fn child_windows(&self) -> Option<Vec<NsWindow>> {
        match self.absent {}
    }

    /// `AppKit.NSWindow.parent`.
    #[cfg_attr(rydshift, rydshift_tool::apple(property = "parent"))]
    pub fn parent(&self) -> Option<NsWindow> {
        match self.absent {}
    }
}
