// AppKit, the Mac's interface.
//
// Written by `tooling/apple/` from the symbol graphs of Xcode build 17F42's SDKs:
// `pixi run generate:apple` writes it again; never edit it.

impl NsColor {
    /// `AppKit.NSColor.setStroke()`.
    #[cfg_attr(rydshift, rydshift_tool::apple(method = "setStroke()"))]
    pub fn set_stroke(&self) {
        match self.absent {}
    }

    /// `AppKit.NSColor.blended(withFraction:of:)`.
    #[cfg_attr(rydshift, rydshift_tool::apple(method = "blended(withFraction:of:)"))]
    pub fn blended(&self, fraction: f64, color: &NsColor) -> Option<NsColor> {
        let _ = (fraction, color);
        match self.absent {}
    }

    /// `AppKit.NSColor.withAlphaComponent(_:)`.
    #[cfg_attr(rydshift, rydshift_tool::apple(method = "withAlphaComponent(_:)"))]
    pub fn with_alpha_component(&self, alpha: f64) -> NsColor {
        let _ = alpha;
        match self.absent {}
    }

    /// `AppKit.NSColor.localizedCatalogNameComponent`.
    #[cfg_attr(
        rydshift,
        rydshift_tool::apple(property = "localizedCatalogNameComponent")
    )]
    pub fn localized_catalog_name_component(&self) -> String {
        match self.absent {}
    }

    /// `AppKit.NSColor.localizedColorNameComponent`.
    #[cfg_attr(
        rydshift,
        rydshift_tool::apple(property = "localizedColorNameComponent")
    )]
    pub fn localized_color_name_component(&self) -> String {
        match self.absent {}
    }

    /// `AppKit.NSColor.redComponent`.
    #[cfg_attr(rydshift, rydshift_tool::apple(property = "redComponent"))]
    pub fn red_component(&self) -> f64 {
        match self.absent {}
    }

    /// `AppKit.NSColor.greenComponent`.
    #[cfg_attr(rydshift, rydshift_tool::apple(property = "greenComponent"))]
    pub fn green_component(&self) -> f64 {
        match self.absent {}
    }

    /// `AppKit.NSColor.blueComponent`.
    #[cfg_attr(rydshift, rydshift_tool::apple(property = "blueComponent"))]
    pub fn blue_component(&self) -> f64 {
        match self.absent {}
    }

    /// `AppKit.NSColor.hueComponent`.
    #[cfg_attr(rydshift, rydshift_tool::apple(property = "hueComponent"))]
    pub fn hue_component(&self) -> f64 {
        match self.absent {}
    }

    /// `AppKit.NSColor.saturationComponent`.
    #[cfg_attr(rydshift, rydshift_tool::apple(property = "saturationComponent"))]
    pub fn saturation_component(&self) -> f64 {
        match self.absent {}
    }
}

impl NsColor {
    /// `AppKit.NSColor.brightnessComponent`.
    #[cfg_attr(rydshift, rydshift_tool::apple(property = "brightnessComponent"))]
    pub fn brightness_component(&self) -> f64 {
        match self.absent {}
    }

    /// `AppKit.NSColor.whiteComponent`.
    #[cfg_attr(rydshift, rydshift_tool::apple(property = "whiteComponent"))]
    pub fn white_component(&self) -> f64 {
        match self.absent {}
    }

    /// `AppKit.NSColor.cyanComponent`.
    #[cfg_attr(rydshift, rydshift_tool::apple(property = "cyanComponent"))]
    pub fn cyan_component(&self) -> f64 {
        match self.absent {}
    }

    /// `AppKit.NSColor.magentaComponent`.
    #[cfg_attr(rydshift, rydshift_tool::apple(property = "magentaComponent"))]
    pub fn magenta_component(&self) -> f64 {
        match self.absent {}
    }

    /// `AppKit.NSColor.yellowComponent`.
    #[cfg_attr(rydshift, rydshift_tool::apple(property = "yellowComponent"))]
    pub fn yellow_component(&self) -> f64 {
        match self.absent {}
    }

    /// `AppKit.NSColor.blackComponent`.
    #[cfg_attr(rydshift, rydshift_tool::apple(property = "blackComponent"))]
    pub fn black_component(&self) -> f64 {
        match self.absent {}
    }

    /// `AppKit.NSColor.colorSpace`.
    #[cfg_attr(rydshift, rydshift_tool::apple(property = "colorSpace"))]
    pub fn color_space(&self) -> NsColorSpace {
        match self.absent {}
    }

    /// `AppKit.NSColor.numberOfComponents`.
    #[cfg_attr(rydshift, rydshift_tool::apple(property = "numberOfComponents"))]
    pub fn number_of_components(&self) -> isize {
        match self.absent {}
    }

    /// `AppKit.NSColor.patternImage`.
    #[cfg_attr(rydshift, rydshift_tool::apple(property = "patternImage"))]
    pub fn pattern_image(&self) -> NsImage {
        match self.absent {}
    }

    /// `AppKit.NSColor.alphaComponent`.
    #[cfg_attr(rydshift, rydshift_tool::apple(property = "alphaComponent"))]
    pub fn alpha_component(&self) -> f64 {
        match self.absent {}
    }
}

impl NsColor {
    /// `AppKit.NSColor.linearExposure`.
    #[cfg_attr(
        rydshift,
        rydshift_tool::apple(property = "linearExposure", available = "macOS 26.0")
    )]
    pub fn linear_exposure(&self, since: SinceMacos26_0) -> f64 {
        let _ = since;
        match self.absent {}
    }

    /// `AppKit.NSColor.init(from:)`.
    #[cfg_attr(rydshift, rydshift_tool::apple(init = "init(from:)"))]
    pub fn with_from(platform: Platform, paste_board: &NsPasteboard) -> Option<NsColor> {
        let _ = paste_board;
        platform.never()
    }

    /// `AppKit.NSColor.write(to:)`.
    #[cfg_attr(rydshift, rydshift_tool::apple(method = "write(to:)"))]
    pub fn write(&self, paste_board: &NsPasteboard) {
        let _ = paste_board;
        match self.absent {}
    }

    /// `AppKit.NSColor.drawSwatch(in:)`.
    #[cfg_attr(rydshift, rydshift_tool::apple(method = "drawSwatch(in:)"))]
    pub fn draw_swatch(&self, rect: CgRect) {
        let _ = rect;
        match self.absent {}
    }

    /// `AppKit.NSColor.init(cgColor:)`.
    #[cfg_attr(rydshift, rydshift_tool::apple(init = "init(cgColor:)"))]
    pub fn with_cg_color(platform: Platform, cg_color: &CgColor) -> Option<NsColor> {
        let _ = cg_color;
        platform.never()
    }

    /// `AppKit.NSColor.cgColor`.
    #[cfg_attr(rydshift, rydshift_tool::apple(property = "cgColor"))]
    pub fn cg_color(&self) -> CgColor {
        match self.absent {}
    }

    /// `AppKit.NSColor.init(pasteboardPropertyList:ofType:)`.
    #[cfg_attr(
        rydshift,
        rydshift_tool::apple(init = "init(pasteboardPropertyList:ofType:)")
    )]
    pub fn with_pasteboard_property_list_of_type(
        platform: Platform,
        property_list: &NsObject,
        type_: &NsPasteboardPasteboardType,
    ) -> Option<NsColor> {
        let _ = (property_list, type_);
        platform.never()
    }

    /// `AppKit.NSColor.systemColorsDidChangeNotification`.
    #[cfg_attr(
        rydshift,
        rydshift_tool::apple(static_property = "systemColorsDidChangeNotification")
    )]
    pub fn system_colors_did_change_notification(platform: Platform) -> NsNotificationName {
        platform.never()
    }

    /// `AppKit.NSColor.accessibilityName`.
    #[cfg_attr(rydshift, rydshift_tool::apple(property = "accessibilityName"))]
    pub fn accessibility_name(&self) -> String {
        match self.absent {}
    }

    /// `AppKit.NSColor.readableTypes(for:)`.
    #[cfg_attr(rydshift, rydshift_tool::apple(static_method = "readableTypes(for:)"))]
    pub fn readable_types(
        platform: Platform,
        pasteboard: &NsPasteboard,
    ) -> Vec<NsPasteboardPasteboardType> {
        let _ = pasteboard;
        platform.never()
    }
}
