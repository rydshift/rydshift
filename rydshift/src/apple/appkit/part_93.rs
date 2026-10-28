// AppKit, the Mac's interface.
//
// Written by `tooling/apple/` from the symbol graphs of Xcode build 17F42's SDKs:
// `pixi run generate:apple` writes it again; never edit it.

impl NsColor {
    /// `AppKit.NSColor.quinarySystemFill`.
    #[cfg_attr(rydshift, rydshift_tool::apple(static_property = "quinarySystemFill"))]
    pub fn quinary_system_fill(platform: Platform) -> NsColor {
        platform.never()
    }

    /// `AppKit.NSColor.controlAccentColor`.
    #[cfg_attr(rydshift, rydshift_tool::apple(static_property = "controlAccentColor"))]
    pub fn control_accent_color(platform: Platform) -> NsColor {
        platform.never()
    }

    /// `AppKit.NSColor.currentControlTint`.
    #[cfg_attr(rydshift, rydshift_tool::apple(static_property = "currentControlTint"))]
    pub fn current_control_tint(platform: Platform) -> NsControlTint {
        platform.never()
    }

    /// `AppKit.NSColor.highlightColor`.
    #[cfg_attr(rydshift, rydshift_tool::apple(static_property = "highlightColor"))]
    pub fn highlight_color(platform: Platform) -> NsColor {
        platform.never()
    }

    /// `AppKit.NSColor.shadowColor`.
    #[cfg_attr(rydshift, rydshift_tool::apple(static_property = "shadowColor"))]
    pub fn shadow_color(platform: Platform) -> NsColor {
        platform.never()
    }

    /// `AppKit.NSColor.highlight(withLevel:)`.
    #[cfg_attr(rydshift, rydshift_tool::apple(method = "highlight(withLevel:)"))]
    pub fn highlight(&self, val: f64) -> Option<NsColor> {
        let _ = val;
        match self.absent {}
    }

    /// `AppKit.NSColor.shadow(withLevel:)`.
    #[cfg_attr(rydshift, rydshift_tool::apple(method = "shadow(withLevel:)"))]
    pub fn shadow(&self, val: f64) -> Option<NsColor> {
        let _ = val;
        match self.absent {}
    }

    /// `AppKit.NSColor.withSystemEffect(_:)`.
    #[cfg_attr(rydshift, rydshift_tool::apple(method = "withSystemEffect(_:)"))]
    pub fn with_system_effect(&self, system_effect: NsColorSystemEffect) -> NsColor {
        let _ = system_effect;
        match self.absent {}
    }

    /// `AppKit.NSColor.set()`.
    #[cfg_attr(rydshift, rydshift_tool::apple(method = "set()"))]
    pub fn set(&self) {
        match self.absent {}
    }

    /// `AppKit.NSColor.setFill()`.
    #[cfg_attr(rydshift, rydshift_tool::apple(method = "setFill()"))]
    pub fn set_fill(&self) {
        match self.absent {}
    }
}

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
