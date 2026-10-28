// AppKit, the Mac's interface.
//
// Written by `tooling/apple/` from the symbol graphs of Xcode build 17F42's SDKs:
// `pixi run generate:apple` writes it again; never edit it.

impl NsFontTraitMask {
    /// `AppKit.NSFontTraitMask.italicFontMask`.
    pub const ITALIC_FONT_MASK: NsFontTraitMask = NsFontTraitMask(1);

    /// `AppKit.NSFontTraitMask.boldFontMask`.
    pub const BOLD_FONT_MASK: NsFontTraitMask = NsFontTraitMask(2);

    /// `AppKit.NSFontTraitMask.unboldFontMask`.
    pub const UNBOLD_FONT_MASK: NsFontTraitMask = NsFontTraitMask(4);

    /// `AppKit.NSFontTraitMask.nonStandardCharacterSetFontMask`.
    pub const NON_STANDARD_CHARACTER_SET_FONT_MASK: NsFontTraitMask = NsFontTraitMask(8);

    /// `AppKit.NSFontTraitMask.narrowFontMask`.
    pub const NARROW_FONT_MASK: NsFontTraitMask = NsFontTraitMask(16);

    /// `AppKit.NSFontTraitMask.expandedFontMask`.
    pub const EXPANDED_FONT_MASK: NsFontTraitMask = NsFontTraitMask(32);

    /// `AppKit.NSFontTraitMask.condensedFontMask`.
    pub const CONDENSED_FONT_MASK: NsFontTraitMask = NsFontTraitMask(64);

    /// `AppKit.NSFontTraitMask.smallCapsFontMask`.
    pub const SMALL_CAPS_FONT_MASK: NsFontTraitMask = NsFontTraitMask(128);

    /// `AppKit.NSFontTraitMask.posterFontMask`.
    pub const POSTER_FONT_MASK: NsFontTraitMask = NsFontTraitMask(256);

    /// `AppKit.NSFontTraitMask.compressedFontMask`.
    pub const COMPRESSED_FONT_MASK: NsFontTraitMask = NsFontTraitMask(512);

    /// `AppKit.NSFontTraitMask.fixedPitchFontMask`.
    pub const FIXED_PITCH_FONT_MASK: NsFontTraitMask = NsFontTraitMask(1024);

    /// `AppKit.NSFontTraitMask.unitalicFontMask`.
    pub const UNITALIC_FONT_MASK: NsFontTraitMask = NsFontTraitMask(16777216);
}

/// `AppKit.NSFont.Weight`.
#[cfg_attr(rydshift, rydshift_tool::apple(structure = "AppKit.NSFont.Weight"))]
pub struct NsFontWeight {
    pub(crate) absent: Absent,
}

impl Clone for NsFontWeight {
    #[cfg_attr(rydshift, rydshift_tool::apple(identity))]
    fn clone(&self) -> Self {
        match self.absent {}
    }
}

impl NsFontWeight {
    /// `AppKit.NSFont.Weight.init(_:)`.
    #[cfg_attr(rydshift, rydshift_tool::apple(init = "init(_:)"))]
    pub fn new(platform: Platform, raw_value: f64) -> NsFontWeight {
        let _ = raw_value;
        platform.never()
    }

    /// `AppKit.NSFont.Weight.init(rawValue:)`.
    #[cfg_attr(rydshift, rydshift_tool::apple(init = "init(rawValue:)"))]
    pub fn with_raw_value(platform: Platform, raw_value: f64) -> NsFontWeight {
        let _ = raw_value;
        platform.never()
    }

    /// `AppKit.NSFont.Weight.ultraLight`.
    #[cfg_attr(rydshift, rydshift_tool::apple(static_property = "ultraLight"))]
    pub fn ultra_light(platform: Platform) -> NsFontWeight {
        platform.never()
    }

    /// `AppKit.NSFont.Weight.thin`.
    #[cfg_attr(rydshift, rydshift_tool::apple(static_property = "thin"))]
    pub fn thin(platform: Platform) -> NsFontWeight {
        platform.never()
    }

    /// `AppKit.NSFont.Weight.light`.
    #[cfg_attr(rydshift, rydshift_tool::apple(static_property = "light"))]
    pub fn light(platform: Platform) -> NsFontWeight {
        platform.never()
    }

    /// `AppKit.NSFont.Weight.regular`.
    #[cfg_attr(rydshift, rydshift_tool::apple(static_property = "regular"))]
    pub fn regular(platform: Platform) -> NsFontWeight {
        platform.never()
    }

    /// `AppKit.NSFont.Weight.medium`.
    #[cfg_attr(rydshift, rydshift_tool::apple(static_property = "medium"))]
    pub fn medium(platform: Platform) -> NsFontWeight {
        platform.never()
    }

    /// `AppKit.NSFont.Weight.semibold`.
    #[cfg_attr(rydshift, rydshift_tool::apple(static_property = "semibold"))]
    pub fn semibold(platform: Platform) -> NsFontWeight {
        platform.never()
    }

    /// `AppKit.NSFont.Weight.bold`.
    #[cfg_attr(rydshift, rydshift_tool::apple(static_property = "bold"))]
    pub fn bold(platform: Platform) -> NsFontWeight {
        platform.never()
    }

    /// `AppKit.NSFont.Weight.heavy`.
    #[cfg_attr(rydshift, rydshift_tool::apple(static_property = "heavy"))]
    pub fn heavy(platform: Platform) -> NsFontWeight {
        platform.never()
    }
}

impl NsFontWeight {
    /// `AppKit.NSFont.Weight.black`.
    #[cfg_attr(rydshift, rydshift_tool::apple(static_property = "black"))]
    pub fn black(platform: Platform) -> NsFontWeight {
        platform.never()
    }
}

/// `AppKit.NSFont.Width`.
#[cfg_attr(rydshift, rydshift_tool::apple(structure = "AppKit.NSFont.Width"))]
pub struct NsFontWidth {
    pub(crate) absent: Absent,
}

impl Clone for NsFontWidth {
    #[cfg_attr(rydshift, rydshift_tool::apple(identity))]
    fn clone(&self) -> Self {
        match self.absent {}
    }
}

impl NsFontWidth {
    /// `AppKit.NSFont.Width.init(_:)`.
    #[cfg_attr(rydshift, rydshift_tool::apple(init = "init(_:)"))]
    pub fn new(platform: Platform, raw_value: f64) -> NsFontWidth {
        let _ = raw_value;
        platform.never()
    }

    /// `AppKit.NSFont.Width.init(rawValue:)`.
    #[cfg_attr(rydshift, rydshift_tool::apple(init = "init(rawValue:)"))]
    pub fn with_raw_value(platform: Platform, raw_value: f64) -> NsFontWidth {
        let _ = raw_value;
        platform.never()
    }

    /// `AppKit.NSFont.Width.compressed`.
    #[cfg_attr(rydshift, rydshift_tool::apple(static_property = "compressed"))]
    pub fn compressed(platform: Platform) -> NsFontWidth {
        platform.never()
    }

    /// `AppKit.NSFont.Width.condensed`.
    #[cfg_attr(rydshift, rydshift_tool::apple(static_property = "condensed"))]
    pub fn condensed(platform: Platform) -> NsFontWidth {
        platform.never()
    }

    /// `AppKit.NSFont.Width.standard`.
    #[cfg_attr(rydshift, rydshift_tool::apple(static_property = "standard"))]
    pub fn standard(platform: Platform) -> NsFontWidth {
        platform.never()
    }

    /// `AppKit.NSFont.Width.expanded`.
    #[cfg_attr(rydshift, rydshift_tool::apple(static_property = "expanded"))]
    pub fn expanded(platform: Platform) -> NsFontWidth {
        platform.never()
    }
}
