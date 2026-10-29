// AppKit, the Mac's interface.
//
// Written by `tooling/apple/` from the symbol graphs of Xcode build 17F42's SDKs:
// `pixi run generate:apple` writes it again; never edit it.

impl NsFont {
    /// `AppKit.NSFont.monospacedSystemFont(ofSize:weight:)`.
    #[cfg_attr(
        rydshift,
        rydshift_tool::apple(static_method = "monospacedSystemFont(ofSize:weight:)")
    )]
    pub fn monospaced_system_font(
        platform: Platform,
        font_size: f64,
        weight: &NsFontWeight,
    ) -> NsFont {
        let _ = (font_size, weight);
        platform.never()
    }

    /// `AppKit.NSFont.withSize(_:)`.
    #[cfg_attr(rydshift, rydshift_tool::apple(method = "withSize(_:)"))]
    pub fn with_size(&self, font_size: f64) -> NsFont {
        let _ = font_size;
        match self.absent {}
    }

    /// `AppKit.NSFont.systemFontSize`.
    #[cfg_attr(rydshift, rydshift_tool::apple(static_property = "systemFontSize"))]
    pub fn system_font_size(platform: Platform) -> f64 {
        platform.never()
    }

    /// `AppKit.NSFont.smallSystemFontSize`.
    #[cfg_attr(
        rydshift,
        rydshift_tool::apple(static_property = "smallSystemFontSize")
    )]
    pub fn small_system_font_size(platform: Platform) -> f64 {
        platform.never()
    }

    /// `AppKit.NSFont.labelFontSize`.
    #[cfg_attr(rydshift, rydshift_tool::apple(static_property = "labelFontSize"))]
    pub fn label_font_size(platform: Platform) -> f64 {
        platform.never()
    }

    /// `AppKit.NSFont.systemFontSize(for:)`.
    #[cfg_attr(rydshift, rydshift_tool::apple(static_method = "systemFontSize(for:)"))]
    pub fn system_font_size_for(platform: Platform, control_size: NsControlControlSize) -> f64 {
        let _ = control_size;
        platform.never()
    }

    /// `AppKit.NSFont.fontName`.
    #[cfg_attr(rydshift, rydshift_tool::apple(property = "fontName"))]
    pub fn font_name(&self) -> String {
        match self.absent {}
    }

    /// `AppKit.NSFont.pointSize`.
    #[cfg_attr(rydshift, rydshift_tool::apple(property = "pointSize"))]
    pub fn point_size(&self) -> f64 {
        match self.absent {}
    }

    /// `AppKit.NSFont.familyName`.
    #[cfg_attr(rydshift, rydshift_tool::apple(property = "familyName"))]
    pub fn family_name(&self) -> Option<String> {
        match self.absent {}
    }

    /// `AppKit.NSFont.displayName`.
    #[cfg_attr(rydshift, rydshift_tool::apple(property = "displayName"))]
    pub fn display_name(&self) -> Option<String> {
        match self.absent {}
    }
}

impl NsFont {
    /// `AppKit.NSFont.fontDescriptor`.
    #[cfg_attr(rydshift, rydshift_tool::apple(property = "fontDescriptor"))]
    pub fn font_descriptor(&self) -> NsFontDescriptor {
        match self.absent {}
    }

    /// `AppKit.NSFont.textTransform`.
    #[cfg_attr(rydshift, rydshift_tool::apple(property = "textTransform"))]
    pub fn text_transform(&self) -> AffineTransform {
        match self.absent {}
    }

    /// `AppKit.NSFont.numberOfGlyphs`.
    #[cfg_attr(rydshift, rydshift_tool::apple(property = "numberOfGlyphs"))]
    pub fn number_of_glyphs(&self) -> isize {
        match self.absent {}
    }

    /// `AppKit.NSFont.coveredCharacterSet`.
    #[cfg_attr(rydshift, rydshift_tool::apple(property = "coveredCharacterSet"))]
    pub fn covered_character_set(&self) -> CharacterSet {
        match self.absent {}
    }

    /// `AppKit.NSFont.boundingRectForFont`.
    #[cfg_attr(rydshift, rydshift_tool::apple(property = "boundingRectForFont"))]
    pub fn bounding_rect_for_font(&self) -> CgRect {
        match self.absent {}
    }

    /// `AppKit.NSFont.maximumAdvancement`.
    #[cfg_attr(rydshift, rydshift_tool::apple(property = "maximumAdvancement"))]
    pub fn maximum_advancement(&self) -> CgSize {
        match self.absent {}
    }

    /// `AppKit.NSFont.ascender`.
    #[cfg_attr(rydshift, rydshift_tool::apple(property = "ascender"))]
    pub fn ascender(&self) -> f64 {
        match self.absent {}
    }

    /// `AppKit.NSFont.descender`.
    #[cfg_attr(rydshift, rydshift_tool::apple(property = "descender"))]
    pub fn descender(&self) -> f64 {
        match self.absent {}
    }

    /// `AppKit.NSFont.leading`.
    #[cfg_attr(rydshift, rydshift_tool::apple(property = "leading"))]
    pub fn leading(&self) -> f64 {
        match self.absent {}
    }

    /// `AppKit.NSFont.underlinePosition`.
    #[cfg_attr(rydshift, rydshift_tool::apple(property = "underlinePosition"))]
    pub fn underline_position(&self) -> f64 {
        match self.absent {}
    }
}

impl NsFont {
    /// `AppKit.NSFont.underlineThickness`.
    #[cfg_attr(rydshift, rydshift_tool::apple(property = "underlineThickness"))]
    pub fn underline_thickness(&self) -> f64 {
        match self.absent {}
    }

    /// `AppKit.NSFont.italicAngle`.
    #[cfg_attr(rydshift, rydshift_tool::apple(property = "italicAngle"))]
    pub fn italic_angle(&self) -> f64 {
        match self.absent {}
    }

    /// `AppKit.NSFont.capHeight`.
    #[cfg_attr(rydshift, rydshift_tool::apple(property = "capHeight"))]
    pub fn cap_height(&self) -> f64 {
        match self.absent {}
    }

    /// `AppKit.NSFont.xHeight`.
    #[cfg_attr(rydshift, rydshift_tool::apple(property = "xHeight"))]
    pub fn x_height(&self) -> f64 {
        match self.absent {}
    }

    /// `AppKit.NSFont.isFixedPitch`.
    #[cfg_attr(rydshift, rydshift_tool::apple(property = "isFixedPitch"))]
    pub fn is_fixed_pitch(&self) -> bool {
        match self.absent {}
    }

    /// `AppKit.NSFont.boundingRect(forCGGlyph:)`.
    #[cfg_attr(rydshift, rydshift_tool::apple(method = "boundingRect(forCGGlyph:)"))]
    pub fn bounding_rect(&self, glyph: u16) -> CgRect {
        let _ = glyph;
        match self.absent {}
    }

    /// `AppKit.NSFont.advancement(forCGGlyph:)`.
    #[cfg_attr(rydshift, rydshift_tool::apple(method = "advancement(forCGGlyph:)"))]
    pub fn advancement(&self, glyph: u16) -> CgSize {
        let _ = glyph;
        match self.absent {}
    }

    /// `AppKit.NSFont.set()`.
    #[cfg_attr(rydshift, rydshift_tool::apple(method = "set()"))]
    pub fn set(&self) {
        match self.absent {}
    }

    /// `AppKit.NSFont.set(in:)`.
    #[cfg_attr(rydshift, rydshift_tool::apple(method = "set(in:)"))]
    pub fn set_in(&self, graphics_context: &NsGraphicsContext) {
        let _ = graphics_context;
        match self.absent {}
    }

    /// `AppKit.NSFont.vertical`.
    #[cfg_attr(rydshift, rydshift_tool::apple(property = "vertical"))]
    pub fn vertical(&self) -> NsFont {
        match self.absent {}
    }
}
