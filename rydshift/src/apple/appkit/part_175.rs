// AppKit, the Mac's interface.
//
// Written by `tooling/apple/` from the symbol graphs of Xcode build 17F42's SDKs:
// `pixi run generate:apple` writes it again; never edit it.

impl NsFontDescriptorVariationKey {
    /// `AppKit.NSFontDescriptor.VariationKey.init(rawValue:)`.
    #[cfg_attr(rydshift, rydshift_tool::apple(init = "init(rawValue:)"))]
    pub fn with_raw_value(platform: Platform, raw_value: &str) -> NsFontDescriptorVariationKey {
        let _ = raw_value;
        platform.never()
    }

    /// `AppKit.NSFontDescriptor.VariationKey.identifier`.
    #[cfg_attr(rydshift, rydshift_tool::apple(static_property = "identifier"))]
    pub fn identifier(platform: Platform) -> NsFontDescriptorVariationKey {
        platform.never()
    }

    /// `AppKit.NSFontDescriptor.VariationKey.minimumValue`.
    #[cfg_attr(rydshift, rydshift_tool::apple(static_property = "minimumValue"))]
    pub fn minimum_value(platform: Platform) -> NsFontDescriptorVariationKey {
        platform.never()
    }

    /// `AppKit.NSFontDescriptor.VariationKey.maximumValue`.
    #[cfg_attr(rydshift, rydshift_tool::apple(static_property = "maximumValue"))]
    pub fn maximum_value(platform: Platform) -> NsFontDescriptorVariationKey {
        platform.never()
    }

    /// `AppKit.NSFontDescriptor.VariationKey.defaultValue`.
    #[cfg_attr(rydshift, rydshift_tool::apple(static_property = "defaultValue"))]
    pub fn default_value(platform: Platform) -> NsFontDescriptorVariationKey {
        platform.never()
    }

    /// `AppKit.NSFontDescriptor.VariationKey.name`.
    #[cfg_attr(rydshift, rydshift_tool::apple(static_property = "name"))]
    pub fn name(platform: Platform) -> NsFontDescriptorVariationKey {
        platform.never()
    }
}

/// `AppKit.NSFontManager`.
#[cfg_attr(rydshift, rydshift_tool::apple(class = "AppKit.NSFontManager"))]
pub struct NsFontManager {
    pub(crate) absent: Absent,
}

impl Clone for NsFontManager {
    #[cfg_attr(rydshift, rydshift_tool::apple(identity))]
    fn clone(&self) -> Self {
        match self.absent {}
    }
}

impl NsFontManager {
    /// The value as a `ObjectiveC.NSObject`, a class it descends from.
    #[cfg_attr(rydshift, rydshift_tool::apple(upcast))]
    pub fn as_ns_object(&self) -> NsObject {
        match self.absent {}
    }

    /// The value, where `object` is a `AppKit.NSFontManager`.
    #[cfg_attr(rydshift, rydshift_tool::apple(downcast))]
    pub fn downcast(object: &NsObject) -> Option<NsFontManager> {
        let _ = object;
        None
    }

    /// Whether `other` is the same object.
    #[cfg_attr(rydshift, rydshift_tool::apple(identical))]
    pub fn identical(&self, other: &NsFontManager) -> bool {
        let _ = other;
        match self.absent {}
    }
}

impl NsFontManager {
    /// `AppKit.NSFontManager.shared`.
    #[cfg_attr(rydshift, rydshift_tool::apple(static_property = "shared"))]
    pub fn shared(platform: Platform) -> NsFontManager {
        platform.never()
    }

    /// `AppKit.NSFontManager.isMultiple`.
    #[cfg_attr(rydshift, rydshift_tool::apple(property = "isMultiple"))]
    pub fn is_multiple(&self) -> bool {
        match self.absent {}
    }

    /// `AppKit.NSFontManager.selectedFont`.
    #[cfg_attr(rydshift, rydshift_tool::apple(property = "selectedFont"))]
    pub fn selected_font(&self) -> Option<NsFont> {
        match self.absent {}
    }

    /// `AppKit.NSFontManager.setSelectedFont(_:isMultiple:)`.
    #[cfg_attr(
        rydshift,
        rydshift_tool::apple(method = "setSelectedFont(_:isMultiple:)")
    )]
    pub fn set_selected_font(&self, font_obj: &NsFont, flag: bool) {
        let _ = (font_obj, flag);
        match self.absent {}
    }

    /// `AppKit.NSFontManager.setFontMenu(_:)`.
    #[cfg_attr(rydshift, rydshift_tool::apple(method = "setFontMenu(_:)"))]
    pub fn set_font_menu(&self, new_menu: &NsMenu) {
        let _ = new_menu;
        match self.absent {}
    }

    /// `AppKit.NSFontManager.fontMenu(_:)`.
    #[cfg_attr(rydshift, rydshift_tool::apple(method = "fontMenu(_:)"))]
    pub fn font_menu(&self, create: bool) -> Option<NsMenu> {
        let _ = create;
        match self.absent {}
    }

    /// `AppKit.NSFontManager.fontPanel(_:)`.
    #[cfg_attr(rydshift, rydshift_tool::apple(method = "fontPanel(_:)"))]
    pub fn font_panel(&self, create: bool) -> Option<NsFontPanel> {
        let _ = create;
        match self.absent {}
    }

    /// `AppKit.NSFontManager.font(withFamily:traits:weight:size:)`.
    #[cfg_attr(
        rydshift,
        rydshift_tool::apple(method = "font(withFamily:traits:weight:size:)")
    )]
    pub fn font(
        &self,
        family: &str,
        traits: &NsFontTraitMask,
        weight: isize,
        size: f64,
    ) -> Option<NsFont> {
        let _ = (family, traits, weight, size);
        match self.absent {}
    }

    /// `AppKit.NSFontManager.traits(of:)`.
    #[cfg_attr(rydshift, rydshift_tool::apple(method = "traits(of:)"))]
    pub fn traits(&self, font_obj: &NsFont) -> NsFontTraitMask {
        let _ = font_obj;
        match self.absent {}
    }

    /// `AppKit.NSFontManager.weight(of:)`.
    #[cfg_attr(rydshift, rydshift_tool::apple(method = "weight(of:)"))]
    pub fn weight(&self, font_obj: &NsFont) -> isize {
        let _ = font_obj;
        match self.absent {}
    }
}
