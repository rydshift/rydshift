// AppKit, the Mac's interface.
//
// Written by `tooling/apple/` from the symbol graphs of Xcode build 17F42's SDKs:
// `pixi run generate:apple` writes it again; never edit it.

impl NsWindow {
    /// Sets `AppKit.NSWindow.isReleasedWhenClosed`.
    #[cfg_attr(rydshift, rydshift_tool::apple(property = "isReleasedWhenClosed", set))]
    pub fn set_is_released_when_closed(&self, value: bool) {
        let _ = value;
        match self.absent {}
    }

    /// `AppKit.NSWindow.miniaturize(_:)`.
    #[cfg_attr(rydshift, rydshift_tool::apple(method = "miniaturize(_:)"))]
    pub fn miniaturize(&self, sender: Option<&NsObject>) {
        let _ = sender;
        match self.absent {}
    }

    /// `AppKit.NSWindow.deminiaturize(_:)`.
    #[cfg_attr(rydshift, rydshift_tool::apple(method = "deminiaturize(_:)"))]
    pub fn deminiaturize(&self, sender: Option<&NsObject>) {
        let _ = sender;
        match self.absent {}
    }

    /// `AppKit.NSWindow.isZoomed`.
    #[cfg_attr(rydshift, rydshift_tool::apple(property = "isZoomed"))]
    pub fn is_zoomed(&self) -> bool {
        match self.absent {}
    }

    /// `AppKit.NSWindow.zoom(_:)`.
    #[cfg_attr(rydshift, rydshift_tool::apple(method = "zoom(_:)"))]
    pub fn zoom(&self, sender: Option<&NsObject>) {
        let _ = sender;
        match self.absent {}
    }

    /// `AppKit.NSWindow.isMiniaturized`.
    #[cfg_attr(rydshift, rydshift_tool::apple(property = "isMiniaturized"))]
    pub fn is_miniaturized(&self) -> bool {
        match self.absent {}
    }

    /// `AppKit.NSWindow.backgroundColor`.
    #[cfg_attr(rydshift, rydshift_tool::apple(property = "backgroundColor"))]
    pub fn background_color(&self) -> Option<NsColor> {
        match self.absent {}
    }

    /// Sets `AppKit.NSWindow.backgroundColor`.
    #[cfg_attr(rydshift, rydshift_tool::apple(property = "backgroundColor", set))]
    pub fn set_background_color(&self, value: Option<&NsColor>) {
        let _ = value;
        match self.absent {}
    }

    /// `AppKit.NSWindow.isMovable`.
    #[cfg_attr(rydshift, rydshift_tool::apple(property = "isMovable"))]
    pub fn is_movable(&self) -> bool {
        match self.absent {}
    }

    /// Sets `AppKit.NSWindow.isMovable`.
    #[cfg_attr(rydshift, rydshift_tool::apple(property = "isMovable", set))]
    pub fn set_is_movable(&self, value: bool) {
        let _ = value;
        match self.absent {}
    }
}

impl NsWindow {
    /// `AppKit.NSWindow.isMovableByWindowBackground`.
    #[cfg_attr(
        rydshift,
        rydshift_tool::apple(property = "isMovableByWindowBackground")
    )]
    pub fn is_movable_by_window_background(&self) -> bool {
        match self.absent {}
    }

    /// Sets `AppKit.NSWindow.isMovableByWindowBackground`.
    #[cfg_attr(
        rydshift,
        rydshift_tool::apple(property = "isMovableByWindowBackground", set)
    )]
    pub fn set_is_movable_by_window_background(&self, value: bool) {
        let _ = value;
        match self.absent {}
    }

    /// `AppKit.NSWindow.hidesOnDeactivate`.
    #[cfg_attr(rydshift, rydshift_tool::apple(property = "hidesOnDeactivate"))]
    pub fn hides_on_deactivate(&self) -> bool {
        match self.absent {}
    }

    /// Sets `AppKit.NSWindow.hidesOnDeactivate`.
    #[cfg_attr(rydshift, rydshift_tool::apple(property = "hidesOnDeactivate", set))]
    pub fn set_hides_on_deactivate(&self, value: bool) {
        let _ = value;
        match self.absent {}
    }

    /// `AppKit.NSWindow.canHide`.
    #[cfg_attr(rydshift, rydshift_tool::apple(property = "canHide"))]
    pub fn can_hide(&self) -> bool {
        match self.absent {}
    }

    /// Sets `AppKit.NSWindow.canHide`.
    #[cfg_attr(rydshift, rydshift_tool::apple(property = "canHide", set))]
    pub fn set_can_hide(&self, value: bool) {
        let _ = value;
        match self.absent {}
    }

    /// `AppKit.NSWindow.center()`.
    #[cfg_attr(rydshift, rydshift_tool::apple(method = "center()"))]
    pub fn center(&self) {
        match self.absent {}
    }

    /// `AppKit.NSWindow.makeKeyAndOrderFront(_:)`.
    #[cfg_attr(rydshift, rydshift_tool::apple(method = "makeKeyAndOrderFront(_:)"))]
    pub fn make_key_and_order_front(&self, sender: Option<&NsObject>) {
        let _ = sender;
        match self.absent {}
    }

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
}

impl NsWindow {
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
}
