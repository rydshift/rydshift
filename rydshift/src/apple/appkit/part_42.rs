// AppKit, the Mac's interface.
//
// Written by `tooling/apple/` from the symbol graphs of Xcode build 17F42's SDKs:
// `pixi run generate:apple` writes it again; never edit it.

impl NsAppearance {
    /// `AppKit.NSAppearance.name`.
    #[cfg_attr(rydshift, rydshift_tool::apple(property = "name"))]
    pub fn name(&self) -> NsAppearanceName {
        match self.absent {}
    }

    /// `AppKit.NSAppearance.performAsCurrentDrawingAppearance(_:)`.
    #[cfg_attr(
        rydshift,
        rydshift_tool::apple(
            method = "performAsCurrentDrawingAppearance(_:)",
            callback = "during"
        )
    )]
    pub fn perform_as_current_drawing_appearance(&self, block: Box<dyn FnMut()>) {
        let _ = block;
        match self.absent {}
    }

    /// `AppKit.NSAppearance.init(named:)`.
    #[cfg_attr(rydshift, rydshift_tool::apple(init = "init(named:)"))]
    pub fn with_named(platform: Platform, name: &NsAppearanceName) -> Option<NsAppearance> {
        let _ = name;
        platform.never()
    }

    /// `AppKit.NSAppearance.init(appearanceNamed:bundle:)`.
    #[cfg_attr(rydshift, rydshift_tool::apple(init = "init(appearanceNamed:bundle:)"))]
    pub fn with_appearance_named_bundle(
        platform: Platform,
        name: &NsAppearanceName,
        bundle: Option<&Bundle>,
    ) -> Option<NsAppearance> {
        let _ = (name, bundle);
        platform.never()
    }

    /// `AppKit.NSAppearance.init(coder:)`.
    #[cfg_attr(rydshift, rydshift_tool::apple(init = "init(coder:)"))]
    pub fn with_coder(platform: Platform, coder: &NsCoder) -> Option<NsAppearance> {
        let _ = coder;
        platform.never()
    }

    /// `AppKit.NSAppearance.allowsVibrancy`.
    #[cfg_attr(rydshift, rydshift_tool::apple(property = "allowsVibrancy"))]
    pub fn allows_vibrancy(&self) -> bool {
        match self.absent {}
    }

    /// `AppKit.NSAppearance.bestMatch(from:)`.
    #[cfg_attr(rydshift, rydshift_tool::apple(method = "bestMatch(from:)"))]
    pub fn best_match(&self, appearances: &[&NsAppearanceName]) -> Option<NsAppearanceName> {
        let _ = appearances;
        match self.absent {}
    }

    /// `AppKit.NSAppearance.currentDrawing()`.
    #[cfg_attr(rydshift, rydshift_tool::apple(static_method = "currentDrawing()"))]
    pub fn current_drawing(platform: Platform) -> NsAppearance {
        platform.never()
    }

    /// `AppKit.NSAppearance.init()`.
    #[cfg_attr(rydshift, rydshift_tool::apple(init = "init()"))]
    pub fn new(platform: Platform) -> NsAppearance {
        platform.never()
    }

    /// `AppKit.NSAppearance.encode(with:)`.
    #[cfg_attr(rydshift, rydshift_tool::apple(method = "encode(with:)"))]
    pub fn encode(&self, coder: &NsCoder) {
        let _ = coder;
        match self.absent {}
    }
}

impl NsAppearance {
    /// `AppKit.NSAppearance.supportsSecureCoding`.
    #[cfg_attr(
        rydshift,
        rydshift_tool::apple(static_property = "supportsSecureCoding")
    )]
    pub fn supports_secure_coding(platform: Platform) -> bool {
        platform.never()
    }
}

/// `any AppKit.NSAppearanceCustomization`.
#[cfg_attr(
    rydshift,
    rydshift_tool::apple(protocol = "AppKit.NSAppearanceCustomization")
)]
pub struct AnyNsAppearanceCustomization {
    pub(crate) absent: Absent,
}

impl Clone for AnyNsAppearanceCustomization {
    #[cfg_attr(rydshift, rydshift_tool::apple(identity))]
    fn clone(&self) -> Self {
        match self.absent {}
    }
}

impl AnyNsAppearanceCustomization {
    /// Whether `other` is the same object.
    #[cfg_attr(rydshift, rydshift_tool::apple(identical))]
    pub fn identical(&self, other: &AnyNsAppearanceCustomization) -> bool {
        let _ = other;
        match self.absent {}
    }
}

/// `AppKit.NSAppearance.Name`.
#[cfg_attr(rydshift, rydshift_tool::apple(structure = "AppKit.NSAppearance.Name"))]
pub struct NsAppearanceName {
    pub(crate) absent: Absent,
}

impl Clone for NsAppearanceName {
    #[cfg_attr(rydshift, rydshift_tool::apple(identity))]
    fn clone(&self) -> Self {
        match self.absent {}
    }
}

impl NsAppearanceName {
    /// `AppKit.NSAppearance.Name.init(_:)`.
    #[cfg_attr(rydshift, rydshift_tool::apple(init = "init(_:)"))]
    pub fn new(platform: Platform, raw_value: &str) -> NsAppearanceName {
        let _ = raw_value;
        platform.never()
    }

    /// `AppKit.NSAppearance.Name.init(rawValue:)`.
    #[cfg_attr(rydshift, rydshift_tool::apple(init = "init(rawValue:)"))]
    pub fn with_raw_value(platform: Platform, raw_value: &str) -> NsAppearanceName {
        let _ = raw_value;
        platform.never()
    }

    /// `AppKit.NSAppearance.Name.aqua`.
    #[cfg_attr(rydshift, rydshift_tool::apple(static_property = "aqua"))]
    pub fn aqua(platform: Platform) -> NsAppearanceName {
        platform.never()
    }

    /// `AppKit.NSAppearance.Name.darkAqua`.
    #[cfg_attr(rydshift, rydshift_tool::apple(static_property = "darkAqua"))]
    pub fn dark_aqua(platform: Platform) -> NsAppearanceName {
        platform.never()
    }

    /// `AppKit.NSAppearance.Name.vibrantDark`.
    #[cfg_attr(rydshift, rydshift_tool::apple(static_property = "vibrantDark"))]
    pub fn vibrant_dark(platform: Platform) -> NsAppearanceName {
        platform.never()
    }

    /// `AppKit.NSAppearance.Name.vibrantLight`.
    #[cfg_attr(rydshift, rydshift_tool::apple(static_property = "vibrantLight"))]
    pub fn vibrant_light(platform: Platform) -> NsAppearanceName {
        platform.never()
    }

    /// `AppKit.NSAppearance.Name.accessibilityHighContrastAqua`.
    #[cfg_attr(
        rydshift,
        rydshift_tool::apple(static_property = "accessibilityHighContrastAqua")
    )]
    pub fn accessibility_high_contrast_aqua(platform: Platform) -> NsAppearanceName {
        platform.never()
    }

    /// `AppKit.NSAppearance.Name.accessibilityHighContrastDarkAqua`.
    #[cfg_attr(
        rydshift,
        rydshift_tool::apple(static_property = "accessibilityHighContrastDarkAqua")
    )]
    pub fn accessibility_high_contrast_dark_aqua(platform: Platform) -> NsAppearanceName {
        platform.never()
    }

    /// `AppKit.NSAppearance.Name.accessibilityHighContrastVibrantLight`.
    #[cfg_attr(
        rydshift,
        rydshift_tool::apple(static_property = "accessibilityHighContrastVibrantLight")
    )]
    pub fn accessibility_high_contrast_vibrant_light(platform: Platform) -> NsAppearanceName {
        platform.never()
    }

    /// `AppKit.NSAppearance.Name.accessibilityHighContrastVibrantDark`.
    #[cfg_attr(
        rydshift,
        rydshift_tool::apple(static_property = "accessibilityHighContrastVibrantDark")
    )]
    pub fn accessibility_high_contrast_vibrant_dark(platform: Platform) -> NsAppearanceName {
        platform.never()
    }
}
