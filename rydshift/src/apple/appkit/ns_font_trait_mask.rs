// AppKit, the Mac's interface.
//
// Written by `tooling/apple/` from the symbol graphs of Xcode build 17F42's SDKs:
// `pixi run generate:apple` writes it again; never edit it.

/// `AppKit.NSFontTraitMask`.
#[cfg_attr(rydshift, rydshift_tool::apple(structure = "AppKit.NSFontTraitMask"))]
pub struct NsFontTraitMask {
    pub(crate) absent: Absent,
}

impl Clone for NsFontTraitMask {
    #[cfg_attr(rydshift, rydshift_tool::apple(identity))]
    fn clone(&self) -> Self {
        match self.absent {}
    }
}

impl NsFontTraitMask {
    /// `AppKit.NSFontTraitMask.italicFontMask`.
    #[cfg_attr(rydshift, rydshift_tool::apple(static_property = "italicFontMask"))]
    pub fn italic_font_mask(platform: Platform) -> NsFontTraitMask {
        platform.never()
    }

    /// `AppKit.NSFontTraitMask.boldFontMask`.
    #[cfg_attr(rydshift, rydshift_tool::apple(static_property = "boldFontMask"))]
    pub fn bold_font_mask(platform: Platform) -> NsFontTraitMask {
        platform.never()
    }

    /// `AppKit.NSFontTraitMask.unboldFontMask`.
    #[cfg_attr(rydshift, rydshift_tool::apple(static_property = "unboldFontMask"))]
    pub fn unbold_font_mask(platform: Platform) -> NsFontTraitMask {
        platform.never()
    }

    /// `AppKit.NSFontTraitMask.nonStandardCharacterSetFontMask`.
    #[cfg_attr(
        rydshift,
        rydshift_tool::apple(static_property = "nonStandardCharacterSetFontMask")
    )]
    pub fn non_standard_character_set_font_mask(platform: Platform) -> NsFontTraitMask {
        platform.never()
    }

    /// `AppKit.NSFontTraitMask.narrowFontMask`.
    #[cfg_attr(rydshift, rydshift_tool::apple(static_property = "narrowFontMask"))]
    pub fn narrow_font_mask(platform: Platform) -> NsFontTraitMask {
        platform.never()
    }

    /// `AppKit.NSFontTraitMask.expandedFontMask`.
    #[cfg_attr(rydshift, rydshift_tool::apple(static_property = "expandedFontMask"))]
    pub fn expanded_font_mask(platform: Platform) -> NsFontTraitMask {
        platform.never()
    }

    /// `AppKit.NSFontTraitMask.condensedFontMask`.
    #[cfg_attr(rydshift, rydshift_tool::apple(static_property = "condensedFontMask"))]
    pub fn condensed_font_mask(platform: Platform) -> NsFontTraitMask {
        platform.never()
    }

    /// `AppKit.NSFontTraitMask.smallCapsFontMask`.
    #[cfg_attr(rydshift, rydshift_tool::apple(static_property = "smallCapsFontMask"))]
    pub fn small_caps_font_mask(platform: Platform) -> NsFontTraitMask {
        platform.never()
    }

    /// `AppKit.NSFontTraitMask.posterFontMask`.
    #[cfg_attr(rydshift, rydshift_tool::apple(static_property = "posterFontMask"))]
    pub fn poster_font_mask(platform: Platform) -> NsFontTraitMask {
        platform.never()
    }

    /// `AppKit.NSFontTraitMask.compressedFontMask`.
    #[cfg_attr(rydshift, rydshift_tool::apple(static_property = "compressedFontMask"))]
    pub fn compressed_font_mask(platform: Platform) -> NsFontTraitMask {
        platform.never()
    }
}

impl NsFontTraitMask {
    /// `AppKit.NSFontTraitMask.fixedPitchFontMask`.
    #[cfg_attr(rydshift, rydshift_tool::apple(static_property = "fixedPitchFontMask"))]
    pub fn fixed_pitch_font_mask(platform: Platform) -> NsFontTraitMask {
        platform.never()
    }

    /// `AppKit.NSFontTraitMask.unitalicFontMask`.
    #[cfg_attr(rydshift, rydshift_tool::apple(static_property = "unitalicFontMask"))]
    pub fn unitalic_font_mask(platform: Platform) -> NsFontTraitMask {
        platform.never()
    }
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
