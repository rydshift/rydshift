// AppKit, the Mac's interface.
//
// Written by `tooling/apple/` from the symbol graphs of Xcode build 17F42's SDKs:
// `pixi run generate:apple` writes it again; never edit it.

impl NsWindow {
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
}

impl NsWindow {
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

    /// `AppKit.NSWindow.convertToBacking(_:)`.
    #[cfg_attr(rydshift, rydshift_tool::apple(method = "convertToBacking(_:)"))]
    pub fn convert_to_backing(&self, rect: CgRect) -> CgRect {
        let _ = rect;
        match self.absent {}
    }

    /// `AppKit.NSWindow.convertFromBacking(_:)`.
    #[cfg_attr(rydshift, rydshift_tool::apple(method = "convertFromBacking(_:)"))]
    pub fn convert_from_backing(&self, rect: CgRect) -> CgRect {
        let _ = rect;
        match self.absent {}
    }
}

impl NsWindow {
    /// `AppKit.NSWindow.convertPointToBacking(_:)`.
    #[cfg_attr(rydshift, rydshift_tool::apple(method = "convertPointToBacking(_:)"))]
    pub fn convert_point_to_backing(&self, point: CgPoint) -> CgPoint {
        let _ = point;
        match self.absent {}
    }

    /// `AppKit.NSWindow.convertPointFromBacking(_:)`.
    #[cfg_attr(rydshift, rydshift_tool::apple(method = "convertPointFromBacking(_:)"))]
    pub fn convert_point_from_backing(&self, point: CgPoint) -> CgPoint {
        let _ = point;
        match self.absent {}
    }

    /// `AppKit.NSWindow.backingScaleFactor`.
    #[cfg_attr(rydshift, rydshift_tool::apple(property = "backingScaleFactor"))]
    pub fn backing_scale_factor(&self) -> f64 {
        match self.absent {}
    }

    /// `AppKit.NSWindow.performClose(_:)`.
    #[cfg_attr(rydshift, rydshift_tool::apple(method = "performClose(_:)"))]
    pub fn perform_close(&self, sender: Option<&NsObject>) {
        let _ = sender;
        match self.absent {}
    }

    /// `AppKit.NSWindow.performMiniaturize(_:)`.
    #[cfg_attr(rydshift, rydshift_tool::apple(method = "performMiniaturize(_:)"))]
    pub fn perform_miniaturize(&self, sender: Option<&NsObject>) {
        let _ = sender;
        match self.absent {}
    }

    /// `AppKit.NSWindow.performZoom(_:)`.
    #[cfg_attr(rydshift, rydshift_tool::apple(method = "performZoom(_:)"))]
    pub fn perform_zoom(&self, sender: Option<&NsObject>) {
        let _ = sender;
        match self.absent {}
    }

    /// `AppKit.NSWindow.dataWithEPS(inside:)`.
    #[cfg_attr(rydshift, rydshift_tool::apple(method = "dataWithEPS(inside:)"))]
    pub fn data_with_eps(&self, rect: CgRect) -> Vec<u8> {
        let _ = rect;
        match self.absent {}
    }

    /// `AppKit.NSWindow.dataWithPDF(inside:)`.
    #[cfg_attr(rydshift, rydshift_tool::apple(method = "dataWithPDF(inside:)"))]
    pub fn data_with_pdf(&self, rect: CgRect) -> Vec<u8> {
        let _ = rect;
        match self.absent {}
    }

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
}
