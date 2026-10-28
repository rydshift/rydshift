// AppKit, the Mac's interface.
//
// Written by `tooling/apple/` from the symbol graphs of Xcode build 17F42's SDKs:
// `pixi run generate:apple` writes it again; never edit it.

impl NsWindow {
    /// `AppKit.NSWindow.titlebarAccessoryViewControllers`.
    #[cfg_attr(
        rydshift,
        rydshift_tool::apple(property = "titlebarAccessoryViewControllers")
    )]
    pub fn titlebar_accessory_view_controllers(&self) -> Vec<NsTitlebarAccessoryViewController> {
        match self.absent {}
    }

    /// Sets `AppKit.NSWindow.titlebarAccessoryViewControllers`.
    #[cfg_attr(
        rydshift,
        rydshift_tool::apple(property = "titlebarAccessoryViewControllers", set)
    )]
    pub fn set_titlebar_accessory_view_controllers(
        &self,
        value: &[&NsTitlebarAccessoryViewController],
    ) {
        let _ = value;
        match self.absent {}
    }

    /// `AppKit.NSWindow.addTitlebarAccessoryViewController(_:)`.
    #[cfg_attr(
        rydshift,
        rydshift_tool::apple(method = "addTitlebarAccessoryViewController(_:)")
    )]
    pub fn add_titlebar_accessory_view_controller(
        &self,
        child_view_controller: &NsTitlebarAccessoryViewController,
    ) {
        let _ = child_view_controller;
        match self.absent {}
    }

    /// `AppKit.NSWindow.insertTitlebarAccessoryViewController(_:at:)`.
    #[cfg_attr(
        rydshift,
        rydshift_tool::apple(method = "insertTitlebarAccessoryViewController(_:at:)")
    )]
    pub fn insert_titlebar_accessory_view_controller(
        &self,
        child_view_controller: &NsTitlebarAccessoryViewController,
        index: isize,
    ) {
        let _ = (child_view_controller, index);
        match self.absent {}
    }

    /// `AppKit.NSWindow.removeTitlebarAccessoryViewController(at:)`.
    #[cfg_attr(
        rydshift,
        rydshift_tool::apple(method = "removeTitlebarAccessoryViewController(at:)")
    )]
    pub fn remove_titlebar_accessory_view_controller(&self, index: isize) {
        let _ = index;
        match self.absent {}
    }

    /// `AppKit.NSWindow.representedURL`.
    #[cfg_attr(rydshift, rydshift_tool::apple(property = "representedURL"))]
    pub fn represented_url(&self) -> Option<Url> {
        match self.absent {}
    }

    /// Sets `AppKit.NSWindow.representedURL`.
    #[cfg_attr(rydshift, rydshift_tool::apple(property = "representedURL", set))]
    pub fn set_represented_url(&self, value: Option<&Url>) {
        let _ = value;
        match self.absent {}
    }

    /// `AppKit.NSWindow.representedFilename`.
    #[cfg_attr(rydshift, rydshift_tool::apple(property = "representedFilename"))]
    pub fn represented_filename(&self) -> String {
        match self.absent {}
    }

    /// Sets `AppKit.NSWindow.representedFilename`.
    #[cfg_attr(rydshift, rydshift_tool::apple(property = "representedFilename", set))]
    pub fn set_represented_filename(&self, value: &str) {
        let _ = value;
        match self.absent {}
    }

    /// `AppKit.NSWindow.setTitleWithRepresentedFilename(_:)`.
    #[cfg_attr(
        rydshift,
        rydshift_tool::apple(method = "setTitleWithRepresentedFilename(_:)")
    )]
    pub fn set_title_with_represented_filename(&self, filename: &str) {
        let _ = filename;
        match self.absent {}
    }
}

impl NsWindow {
    /// `AppKit.NSWindow.isExcludedFromWindowsMenu`.
    #[cfg_attr(rydshift, rydshift_tool::apple(property = "isExcludedFromWindowsMenu"))]
    pub fn is_excluded_from_windows_menu(&self) -> bool {
        match self.absent {}
    }

    /// Sets `AppKit.NSWindow.isExcludedFromWindowsMenu`.
    #[cfg_attr(
        rydshift,
        rydshift_tool::apple(property = "isExcludedFromWindowsMenu", set)
    )]
    pub fn set_is_excluded_from_windows_menu(&self, value: bool) {
        let _ = value;
        match self.absent {}
    }

    /// `AppKit.NSWindow.contentView`.
    #[cfg_attr(rydshift, rydshift_tool::apple(property = "contentView"))]
    pub fn content_view(&self) -> Option<NsView> {
        match self.absent {}
    }

    /// Sets `AppKit.NSWindow.contentView`.
    #[cfg_attr(rydshift, rydshift_tool::apple(property = "contentView", set))]
    pub fn set_content_view(&self, value: Option<&NsView>) {
        let _ = value;
        match self.absent {}
    }

    /// `AppKit.NSWindow.windowNumber`.
    #[cfg_attr(rydshift, rydshift_tool::apple(property = "windowNumber"))]
    pub fn window_number(&self) -> isize {
        match self.absent {}
    }

    /// `AppKit.NSWindow.styleMask`.
    #[cfg_attr(rydshift, rydshift_tool::apple(property = "styleMask"))]
    pub fn style_mask(&self) -> NsWindowStyleMask {
        match self.absent {}
    }

    /// Sets `AppKit.NSWindow.styleMask`.
    #[cfg_attr(rydshift, rydshift_tool::apple(property = "styleMask", set))]
    pub fn set_style_mask(&self, value: &NsWindowStyleMask) {
        let _ = value;
        match self.absent {}
    }

    /// `AppKit.NSWindow.fieldEditor(_:for:)`.
    #[cfg_attr(rydshift, rydshift_tool::apple(method = "fieldEditor(_:for:)"))]
    pub fn field_editor(&self, create_flag: bool, object: Option<&NsObject>) -> Option<NsText> {
        let _ = (create_flag, object);
        match self.absent {}
    }

    /// `AppKit.NSWindow.endEditing(for:)`.
    #[cfg_attr(rydshift, rydshift_tool::apple(method = "endEditing(for:)"))]
    pub fn end_editing(&self, object: Option<&NsObject>) {
        let _ = object;
        match self.absent {}
    }

    /// `AppKit.NSWindow.constrainFrameRect(_:to:)`.
    #[cfg_attr(rydshift, rydshift_tool::apple(method = "constrainFrameRect(_:to:)"))]
    pub fn constrain_frame_rect(&self, frame_rect: CgRect, screen: Option<&NsScreen>) -> CgRect {
        let _ = (frame_rect, screen);
        match self.absent {}
    }
}
