// AppKit, the Mac's interface.
//
// Written by `tooling/apple/` from the symbol graphs of Xcode build 17F42's SDKs:
// `pixi run generate:apple` writes it again; never edit it.

impl NsWindow {
    /// `AppKit.NSWindow.viewsNeedDisplay`.
    #[cfg_attr(rydshift, rydshift_tool::apple(property = "viewsNeedDisplay"))]
    pub fn views_need_display(&self) -> bool {
        match self.absent {}
    }

    /// Sets `AppKit.NSWindow.viewsNeedDisplay`.
    #[cfg_attr(rydshift, rydshift_tool::apple(property = "viewsNeedDisplay", set))]
    pub fn set_views_need_display(&self, value: bool) {
        let _ = value;
        match self.absent {}
    }

    /// `AppKit.NSWindow.displayIfNeeded()`.
    #[cfg_attr(rydshift, rydshift_tool::apple(method = "displayIfNeeded()"))]
    pub fn display_if_needed(&self) {
        match self.absent {}
    }

    /// `AppKit.NSWindow.display()`.
    #[cfg_attr(rydshift, rydshift_tool::apple(method = "display()"))]
    pub fn display(&self) {
        match self.absent {}
    }

    /// `AppKit.NSWindow.preservesContentDuringLiveResize`.
    #[cfg_attr(
        rydshift,
        rydshift_tool::apple(property = "preservesContentDuringLiveResize")
    )]
    pub fn preserves_content_during_live_resize(&self) -> bool {
        match self.absent {}
    }

    /// Sets `AppKit.NSWindow.preservesContentDuringLiveResize`.
    #[cfg_attr(
        rydshift,
        rydshift_tool::apple(property = "preservesContentDuringLiveResize", set)
    )]
    pub fn set_preserves_content_during_live_resize(&self, value: bool) {
        let _ = value;
        match self.absent {}
    }

    /// `AppKit.NSWindow.update()`.
    #[cfg_attr(rydshift, rydshift_tool::apple(method = "update()"))]
    pub fn update(&self) {
        match self.absent {}
    }

    /// `AppKit.NSWindow.makeFirstResponder(_:)`.
    #[cfg_attr(rydshift, rydshift_tool::apple(method = "makeFirstResponder(_:)"))]
    pub fn make_first_responder(&self, responder: Option<&NsResponder>) -> bool {
        let _ = responder;
        match self.absent {}
    }

    /// `AppKit.NSWindow.firstResponder`.
    #[cfg_attr(rydshift, rydshift_tool::apple(property = "firstResponder"))]
    pub fn first_responder(&self) -> Option<NsResponder> {
        match self.absent {}
    }

    /// `AppKit.NSWindow.resizeFlags`.
    #[cfg_attr(rydshift, rydshift_tool::apple(property = "resizeFlags"))]
    pub fn resize_flags(&self) -> NsEventModifierFlags {
        match self.absent {}
    }
}

impl NsWindow {
    /// `AppKit.NSWindow.close()`.
    #[cfg_attr(rydshift, rydshift_tool::apple(method = "close()"))]
    pub fn close(&self) {
        match self.absent {}
    }

    /// `AppKit.NSWindow.isReleasedWhenClosed`.
    #[cfg_attr(rydshift, rydshift_tool::apple(property = "isReleasedWhenClosed"))]
    pub fn is_released_when_closed(&self) -> bool {
        match self.absent {}
    }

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
}

impl NsWindow {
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
}
