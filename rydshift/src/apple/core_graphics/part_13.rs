// CoreGraphics: its geometry, which CoreFoundation declares, and its own types.
//
// Written by `tooling/apple/` from the symbol graphs of Xcode build 17F42's SDKs:
// `pixi run generate:apple` writes it again; never edit it.

impl CgEventSource {
    /// `CoreGraphics.CGEventSource.init(event:)`.
    #[cfg_attr(
        rydshift,
        rydshift_tool::apple(init = "init(event:)", available = "macOS 15.0, macCatalyst 18.0")
    )]
    pub fn with_event(platform: Platform, event: Option<&CgEvent>) -> Option<CgEventSource> {
        let _ = event;
        platform.never()
    }

    /// `CoreGraphics.CGEventSource.keyboardType`.
    #[cfg_attr(
        rydshift,
        rydshift_tool::apple(
            property = "keyboardType",
            available = "macOS 15.0, macCatalyst 18.0"
        )
    )]
    pub fn keyboard_type(&self) -> u32 {
        match self.absent {}
    }

    /// Sets `CoreGraphics.CGEventSource.keyboardType`.
    #[cfg_attr(
        rydshift,
        rydshift_tool::apple(
            property = "keyboardType",
            set,
            available = "macOS 15.0, macCatalyst 18.0"
        )
    )]
    pub fn set_keyboard_type(&self, value: u32) {
        let _ = value;
        match self.absent {}
    }

    /// `CoreGraphics.CGEventSource.pixelsPerLine`.
    #[cfg_attr(
        rydshift,
        rydshift_tool::apple(
            property = "pixelsPerLine",
            available = "macOS 15.0, macCatalyst 18.0"
        )
    )]
    pub fn pixels_per_line(&self) -> f64 {
        match self.absent {}
    }

    /// Sets `CoreGraphics.CGEventSource.pixelsPerLine`.
    #[cfg_attr(
        rydshift,
        rydshift_tool::apple(
            property = "pixelsPerLine",
            set,
            available = "macOS 15.0, macCatalyst 18.0"
        )
    )]
    pub fn set_pixels_per_line(&self, value: f64) {
        let _ = value;
        match self.absent {}
    }

    /// `CoreGraphics.CGEventSource.userData`.
    #[cfg_attr(
        rydshift,
        rydshift_tool::apple(property = "userData", available = "macOS 15.0, macCatalyst 18.0")
    )]
    pub fn user_data(&self) -> i64 {
        match self.absent {}
    }

    /// Sets `CoreGraphics.CGEventSource.userData`.
    #[cfg_attr(
        rydshift,
        rydshift_tool::apple(
            property = "userData",
            set,
            available = "macOS 15.0, macCatalyst 18.0"
        )
    )]
    pub fn set_user_data(&self, value: i64) {
        let _ = value;
        match self.absent {}
    }

    /// `CoreGraphics.CGEventSource.localEventsSuppressionInterval`.
    #[cfg_attr(
        rydshift,
        rydshift_tool::apple(
            property = "localEventsSuppressionInterval",
            available = "macOS 15.0, macCatalyst 18.0"
        )
    )]
    pub fn local_events_suppression_interval(&self) -> f64 {
        match self.absent {}
    }

    /// Sets `CoreGraphics.CGEventSource.localEventsSuppressionInterval`.
    #[cfg_attr(
        rydshift,
        rydshift_tool::apple(
            property = "localEventsSuppressionInterval",
            set,
            available = "macOS 15.0, macCatalyst 18.0"
        )
    )]
    pub fn set_local_events_suppression_interval(&self, value: f64) {
        let _ = value;
        match self.absent {}
    }
}

/// `CoreGraphics.CGFont`.
#[cfg_attr(rydshift, rydshift_tool::apple(class = "CoreGraphics.CGFont"))]
pub struct CgFont {
    pub(crate) absent: Absent,
}

impl Clone for CgFont {
    #[cfg_attr(rydshift, rydshift_tool::apple(identity))]
    fn clone(&self) -> Self {
        match self.absent {}
    }
}

impl CgFont {
    /// Whether `other` is the same object.
    #[cfg_attr(rydshift, rydshift_tool::apple(identical))]
    pub fn identical(&self, other: &CgFont) -> bool {
        let _ = other;
        match self.absent {}
    }
}

impl CgFont {
    /// `CoreGraphics.CGFont.init(_:)`.
    #[cfg_attr(rydshift, rydshift_tool::apple(init = "init(_:)"))]
    pub fn new(platform: Platform, provider: &CgDataProvider) -> Option<CgFont> {
        let _ = provider;
        platform.never()
    }

    /// `CoreGraphics.CGFont.numberOfGlyphs`.
    #[cfg_attr(rydshift, rydshift_tool::apple(property = "numberOfGlyphs"))]
    pub fn number_of_glyphs(&self) -> isize {
        match self.absent {}
    }

    /// `CoreGraphics.CGFont.unitsPerEm`.
    #[cfg_attr(rydshift, rydshift_tool::apple(property = "unitsPerEm"))]
    pub fn units_per_em(&self) -> i32 {
        match self.absent {}
    }

    /// `CoreGraphics.CGFont.ascent`.
    #[cfg_attr(rydshift, rydshift_tool::apple(property = "ascent"))]
    pub fn ascent(&self) -> i32 {
        match self.absent {}
    }

    /// `CoreGraphics.CGFont.descent`.
    #[cfg_attr(rydshift, rydshift_tool::apple(property = "descent"))]
    pub fn descent(&self) -> i32 {
        match self.absent {}
    }

    /// `CoreGraphics.CGFont.leading`.
    #[cfg_attr(rydshift, rydshift_tool::apple(property = "leading"))]
    pub fn leading(&self) -> i32 {
        match self.absent {}
    }

    /// `CoreGraphics.CGFont.capHeight`.
    #[cfg_attr(rydshift, rydshift_tool::apple(property = "capHeight"))]
    pub fn cap_height(&self) -> i32 {
        match self.absent {}
    }

    /// `CoreGraphics.CGFont.xHeight`.
    #[cfg_attr(rydshift, rydshift_tool::apple(property = "xHeight"))]
    pub fn x_height(&self) -> i32 {
        match self.absent {}
    }

    /// `CoreGraphics.CGFont.fontBBox`.
    #[cfg_attr(rydshift, rydshift_tool::apple(property = "fontBBox"))]
    pub fn font_b_box(&self) -> CgRect {
        match self.absent {}
    }

    /// `CoreGraphics.CGFont.italicAngle`.
    #[cfg_attr(rydshift, rydshift_tool::apple(property = "italicAngle"))]
    pub fn italic_angle(&self) -> f64 {
        match self.absent {}
    }
}

impl CgFont {
    /// `CoreGraphics.CGFont.stemV`.
    #[cfg_attr(rydshift, rydshift_tool::apple(property = "stemV"))]
    pub fn stem_v(&self) -> f64 {
        match self.absent {}
    }

    /// `CoreGraphics.CGFont.canCreatePostScriptSubset(_:)`.
    #[cfg_attr(
        rydshift,
        rydshift_tool::apple(method = "canCreatePostScriptSubset(_:)")
    )]
    pub fn can_create_post_script_subset(&self, format: CgFontPostScriptFormat) -> bool {
        let _ = format;
        match self.absent {}
    }
}

/// `CoreGraphics.CGFontPostScriptFormat`.
#[cfg_attr(
    rydshift,
    rydshift_tool::apple(raw = "CoreGraphics.CGFontPostScriptFormat")
)]
#[derive(Clone, Copy, PartialEq, Eq, Hash, Debug)]
pub struct CgFontPostScriptFormat(pub i32);
