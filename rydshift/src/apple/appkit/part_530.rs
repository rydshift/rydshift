// AppKit, the Mac's interface.
//
// Written by `tooling/apple/` from the symbol graphs of Xcode build 17F42's SDKs:
// `pixi run generate:apple` writes it again; never edit it.

impl NsWindow {
    /// Sets `AppKit.NSWindow.title`.
    #[cfg_attr(rydshift, rydshift_tool::apple(property = "title", set))]
    pub fn set_title(&self, value: &str) {
        let _ = value;
        match self.absent {}
    }

    /// `AppKit.NSWindow.subtitle`.
    #[cfg_attr(rydshift, rydshift_tool::apple(property = "subtitle"))]
    pub fn subtitle(&self) -> String {
        match self.absent {}
    }

    /// Sets `AppKit.NSWindow.subtitle`.
    #[cfg_attr(rydshift, rydshift_tool::apple(property = "subtitle", set))]
    pub fn set_subtitle(&self, value: &str) {
        let _ = value;
        match self.absent {}
    }

    /// `AppKit.NSWindow.titleVisibility`.
    #[cfg_attr(rydshift, rydshift_tool::apple(property = "titleVisibility"))]
    pub fn title_visibility(&self) -> NsWindowTitleVisibility {
        match self.absent {}
    }

    /// Sets `AppKit.NSWindow.titleVisibility`.
    #[cfg_attr(rydshift, rydshift_tool::apple(property = "titleVisibility", set))]
    pub fn set_title_visibility(&self, value: NsWindowTitleVisibility) {
        let _ = value;
        match self.absent {}
    }

    /// `AppKit.NSWindow.titlebarAppearsTransparent`.
    #[cfg_attr(
        rydshift,
        rydshift_tool::apple(property = "titlebarAppearsTransparent")
    )]
    pub fn titlebar_appears_transparent(&self) -> bool {
        match self.absent {}
    }

    /// Sets `AppKit.NSWindow.titlebarAppearsTransparent`.
    #[cfg_attr(
        rydshift,
        rydshift_tool::apple(property = "titlebarAppearsTransparent", set)
    )]
    pub fn set_titlebar_appears_transparent(&self, value: bool) {
        let _ = value;
        match self.absent {}
    }

    /// `AppKit.NSWindow.toolbarStyle`.
    #[cfg_attr(rydshift, rydshift_tool::apple(property = "toolbarStyle"))]
    pub fn toolbar_style(&self) -> NsWindowToolbarStyle {
        match self.absent {}
    }

    /// Sets `AppKit.NSWindow.toolbarStyle`.
    #[cfg_attr(rydshift, rydshift_tool::apple(property = "toolbarStyle", set))]
    pub fn set_toolbar_style(&self, value: NsWindowToolbarStyle) {
        let _ = value;
        match self.absent {}
    }

    /// `AppKit.NSWindow.contentLayoutRect`.
    #[cfg_attr(rydshift, rydshift_tool::apple(property = "contentLayoutRect"))]
    pub fn content_layout_rect(&self) -> CgRect {
        match self.absent {}
    }
}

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
