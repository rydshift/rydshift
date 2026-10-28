// AppKit, the Mac's interface.
//
// Written by `tooling/apple/` from the symbol graphs of Xcode build 17F42's SDKs:
// `pixi run generate:apple` writes it again; never edit it.

impl NsWindow {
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
}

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
