// AppKit, the Mac's interface.
//
// Written by `tooling/apple/` from the symbol graphs of Xcode build 17F42's SDKs:
// `pixi run generate:apple` writes it again; never edit it.

impl NsWindow {
    /// `AppKit.NSWindow.orderFront(_:)`.
    #[cfg_attr(rydshift, rydshift_tool::apple(method = "orderFront(_:)"))]
    pub fn order_front(&self, sender: Option<&NsObject>) {
        let _ = sender;
        match self.absent {}
    }

    /// `AppKit.NSWindow.orderBack(_:)`.
    #[cfg_attr(rydshift, rydshift_tool::apple(method = "orderBack(_:)"))]
    pub fn order_back(&self, sender: Option<&NsObject>) {
        let _ = sender;
        match self.absent {}
    }

    /// `AppKit.NSWindow.orderOut(_:)`.
    #[cfg_attr(rydshift, rydshift_tool::apple(method = "orderOut(_:)"))]
    pub fn order_out(&self, sender: Option<&NsObject>) {
        let _ = sender;
        match self.absent {}
    }

    /// `AppKit.NSWindow.order(_:relativeTo:)`.
    #[cfg_attr(rydshift, rydshift_tool::apple(method = "order(_:relativeTo:)"))]
    pub fn order(&self, place: NsWindowOrderingMode, other_win: isize) {
        let _ = (place, other_win);
        match self.absent {}
    }

    /// `AppKit.NSWindow.orderFrontRegardless()`.
    #[cfg_attr(rydshift, rydshift_tool::apple(method = "orderFrontRegardless()"))]
    pub fn order_front_regardless(&self) {
        match self.absent {}
    }

    /// `AppKit.NSWindow.miniwindowImage`.
    #[cfg_attr(rydshift, rydshift_tool::apple(property = "miniwindowImage"))]
    pub fn miniwindow_image(&self) -> Option<NsImage> {
        match self.absent {}
    }

    /// Sets `AppKit.NSWindow.miniwindowImage`.
    #[cfg_attr(rydshift, rydshift_tool::apple(property = "miniwindowImage", set))]
    pub fn set_miniwindow_image(&self, value: Option<&NsImage>) {
        let _ = value;
        match self.absent {}
    }

    /// `AppKit.NSWindow.miniwindowTitle`.
    #[cfg_attr(rydshift, rydshift_tool::apple(property = "miniwindowTitle"))]
    pub fn miniwindow_title(&self) -> Option<String> {
        match self.absent {}
    }

    /// Sets `AppKit.NSWindow.miniwindowTitle`.
    #[cfg_attr(rydshift, rydshift_tool::apple(property = "miniwindowTitle", set))]
    pub fn set_miniwindow_title(&self, value: Option<&str>) {
        let _ = value;
        match self.absent {}
    }

    /// `AppKit.NSWindow.dockTile`.
    #[cfg_attr(rydshift, rydshift_tool::apple(property = "dockTile"))]
    pub fn dock_tile(&self) -> NsDockTile {
        match self.absent {}
    }
}

impl NsWindow {
    /// `AppKit.NSWindow.isDocumentEdited`.
    #[cfg_attr(rydshift, rydshift_tool::apple(property = "isDocumentEdited"))]
    pub fn is_document_edited(&self) -> bool {
        match self.absent {}
    }

    /// Sets `AppKit.NSWindow.isDocumentEdited`.
    #[cfg_attr(rydshift, rydshift_tool::apple(property = "isDocumentEdited", set))]
    pub fn set_is_document_edited(&self, value: bool) {
        let _ = value;
        match self.absent {}
    }

    /// `AppKit.NSWindow.isVisible`.
    #[cfg_attr(rydshift, rydshift_tool::apple(property = "isVisible"))]
    pub fn is_visible(&self) -> bool {
        match self.absent {}
    }

    /// `AppKit.NSWindow.isKeyWindow`.
    #[cfg_attr(rydshift, rydshift_tool::apple(property = "isKeyWindow"))]
    pub fn is_key_window(&self) -> bool {
        match self.absent {}
    }

    /// `AppKit.NSWindow.isMainWindow`.
    #[cfg_attr(rydshift, rydshift_tool::apple(property = "isMainWindow"))]
    pub fn is_main_window(&self) -> bool {
        match self.absent {}
    }

    /// `AppKit.NSWindow.canBecomeKey`.
    #[cfg_attr(rydshift, rydshift_tool::apple(property = "canBecomeKey"))]
    pub fn can_become_key(&self) -> bool {
        match self.absent {}
    }

    /// `AppKit.NSWindow.canBecomeMain`.
    #[cfg_attr(rydshift, rydshift_tool::apple(property = "canBecomeMain"))]
    pub fn can_become_main(&self) -> bool {
        match self.absent {}
    }

    /// `AppKit.NSWindow.makeKey()`.
    #[cfg_attr(rydshift, rydshift_tool::apple(method = "makeKey()"))]
    pub fn make_key(&self) {
        match self.absent {}
    }

    /// `AppKit.NSWindow.makeMain()`.
    #[cfg_attr(rydshift, rydshift_tool::apple(method = "makeMain()"))]
    pub fn make_main(&self) {
        match self.absent {}
    }

    /// `AppKit.NSWindow.becomeKey()`.
    #[cfg_attr(rydshift, rydshift_tool::apple(method = "becomeKey()"))]
    pub fn become_key(&self) {
        match self.absent {}
    }
}

impl NsWindow {
    /// `AppKit.NSWindow.resignKey()`.
    #[cfg_attr(rydshift, rydshift_tool::apple(method = "resignKey()"))]
    pub fn resign_key(&self) {
        match self.absent {}
    }

    /// `AppKit.NSWindow.becomeMain()`.
    #[cfg_attr(rydshift, rydshift_tool::apple(method = "becomeMain()"))]
    pub fn become_main(&self) {
        match self.absent {}
    }

    /// `AppKit.NSWindow.resignMain()`.
    #[cfg_attr(rydshift, rydshift_tool::apple(method = "resignMain()"))]
    pub fn resign_main(&self) {
        match self.absent {}
    }

    /// `AppKit.NSWindow.worksWhenModal`.
    #[cfg_attr(rydshift, rydshift_tool::apple(property = "worksWhenModal"))]
    pub fn works_when_modal(&self) -> bool {
        match self.absent {}
    }

    /// `AppKit.NSWindow.preventsApplicationTerminationWhenModal`.
    #[cfg_attr(
        rydshift,
        rydshift_tool::apple(property = "preventsApplicationTerminationWhenModal")
    )]
    pub fn prevents_application_termination_when_modal(&self) -> bool {
        match self.absent {}
    }

    /// Sets `AppKit.NSWindow.preventsApplicationTerminationWhenModal`.
    #[cfg_attr(
        rydshift,
        rydshift_tool::apple(property = "preventsApplicationTerminationWhenModal", set)
    )]
    pub fn set_prevents_application_termination_when_modal(&self, value: bool) {
        let _ = value;
        match self.absent {}
    }

    /// `AppKit.NSWindow.convertToScreen(_:)`.
    #[cfg_attr(rydshift, rydshift_tool::apple(method = "convertToScreen(_:)"))]
    pub fn convert_to_screen(&self, rect: CgRect) -> CgRect {
        let _ = rect;
        match self.absent {}
    }

    /// `AppKit.NSWindow.convertFromScreen(_:)`.
    #[cfg_attr(rydshift, rydshift_tool::apple(method = "convertFromScreen(_:)"))]
    pub fn convert_from_screen(&self, rect: CgRect) -> CgRect {
        let _ = rect;
        match self.absent {}
    }

    /// `AppKit.NSWindow.convertPoint(toScreen:)`.
    #[cfg_attr(rydshift, rydshift_tool::apple(method = "convertPoint(toScreen:)"))]
    pub fn convert_point_to_screen(&self, point: CgPoint) -> CgPoint {
        let _ = point;
        match self.absent {}
    }

    /// `AppKit.NSWindow.convertPoint(fromScreen:)`.
    #[cfg_attr(rydshift, rydshift_tool::apple(method = "convertPoint(fromScreen:)"))]
    pub fn convert_point_from_screen(&self, point: CgPoint) -> CgPoint {
        let _ = point;
        match self.absent {}
    }
}
