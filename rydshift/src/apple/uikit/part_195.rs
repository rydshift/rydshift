// UIKit, the interface of iOS and Mac Catalyst.
//
// Written by `tooling/apple/` from the symbol graphs of Xcode build 17F42's SDKs:
// `pixi run generate:apple` writes it again; never edit it.

impl UiFont {
    /// `UIKit.UIFont.systemFont(ofSize:weight:width:)`.
    #[cfg_attr(
        rydshift,
        rydshift_tool::apple(static_method = "systemFont(ofSize:weight:width:)")
    )]
    pub fn system_font_of_size_weight_width(
        platform: Platform,
        font_size: f64,
        weight: &UiFontWeight,
        width: &UiFontWidth,
    ) -> UiFont {
        let _ = (font_size, weight, width);
        platform.never()
    }

    /// `UIKit.UIFont.monospacedSystemFont(ofSize:weight:)`.
    #[cfg_attr(
        rydshift,
        rydshift_tool::apple(static_method = "monospacedSystemFont(ofSize:weight:)")
    )]
    pub fn monospaced_system_font(
        platform: Platform,
        font_size: f64,
        weight: &UiFontWeight,
    ) -> UiFont {
        let _ = (font_size, weight);
        platform.never()
    }

    /// `UIKit.UIFont.familyName`.
    #[cfg_attr(rydshift, rydshift_tool::apple(property = "familyName"))]
    pub fn family_name(&self) -> String {
        match self.absent {}
    }

    /// `UIKit.UIFont.fontName`.
    #[cfg_attr(rydshift, rydshift_tool::apple(property = "fontName"))]
    pub fn font_name(&self) -> String {
        match self.absent {}
    }

    /// `UIKit.UIFont.pointSize`.
    #[cfg_attr(rydshift, rydshift_tool::apple(property = "pointSize"))]
    pub fn point_size(&self) -> f64 {
        match self.absent {}
    }

    /// `UIKit.UIFont.ascender`.
    #[cfg_attr(rydshift, rydshift_tool::apple(property = "ascender"))]
    pub fn ascender(&self) -> f64 {
        match self.absent {}
    }

    /// `UIKit.UIFont.descender`.
    #[cfg_attr(rydshift, rydshift_tool::apple(property = "descender"))]
    pub fn descender(&self) -> f64 {
        match self.absent {}
    }

    /// `UIKit.UIFont.capHeight`.
    #[cfg_attr(rydshift, rydshift_tool::apple(property = "capHeight"))]
    pub fn cap_height(&self) -> f64 {
        match self.absent {}
    }

    /// `UIKit.UIFont.xHeight`.
    #[cfg_attr(rydshift, rydshift_tool::apple(property = "xHeight"))]
    pub fn x_height(&self) -> f64 {
        match self.absent {}
    }

    /// `UIKit.UIFont.lineHeight`.
    #[cfg_attr(rydshift, rydshift_tool::apple(property = "lineHeight"))]
    pub fn line_height(&self) -> f64 {
        match self.absent {}
    }
}

impl UiFont {
    /// `UIKit.UIFont.leading`.
    #[cfg_attr(rydshift, rydshift_tool::apple(property = "leading"))]
    pub fn leading(&self) -> f64 {
        match self.absent {}
    }

    /// `UIKit.UIFont.withSize(_:)`.
    #[cfg_attr(rydshift, rydshift_tool::apple(method = "withSize(_:)"))]
    pub fn with_size(&self, font_size: f64) -> UiFont {
        let _ = font_size;
        match self.absent {}
    }

    /// `UIKit.UIFont.init(descriptor:size:)`.
    #[cfg_attr(rydshift, rydshift_tool::apple(init = "init(descriptor:size:)"))]
    pub fn with_descriptor_size(
        platform: Platform,
        descriptor: &UiFontDescriptor,
        point_size: f64,
    ) -> UiFont {
        let _ = (descriptor, point_size);
        platform.never()
    }

    /// `UIKit.UIFont.fontDescriptor`.
    #[cfg_attr(rydshift, rydshift_tool::apple(property = "fontDescriptor"))]
    pub fn font_descriptor(&self) -> UiFontDescriptor {
        match self.absent {}
    }

    /// `UIKit.UIFont.init(coder:)`.
    #[cfg_attr(rydshift, rydshift_tool::apple(init = "init(coder:)"))]
    pub fn with_coder(platform: Platform, coder: &NsCoder) -> Option<UiFont> {
        let _ = coder;
        platform.never()
    }

    /// `UIKit.UIFont.labelFontSize`.
    #[cfg_attr(rydshift, rydshift_tool::apple(static_property = "labelFontSize"))]
    pub fn label_font_size(platform: Platform) -> f64 {
        platform.never()
    }

    /// `UIKit.UIFont.buttonFontSize`.
    #[cfg_attr(rydshift, rydshift_tool::apple(static_property = "buttonFontSize"))]
    pub fn button_font_size(platform: Platform) -> f64 {
        platform.never()
    }

    /// `UIKit.UIFont.smallSystemFontSize`.
    #[cfg_attr(
        rydshift,
        rydshift_tool::apple(static_property = "smallSystemFontSize")
    )]
    pub fn small_system_font_size(platform: Platform) -> f64 {
        platform.never()
    }

    /// `UIKit.UIFont.systemFontSize`.
    #[cfg_attr(rydshift, rydshift_tool::apple(static_property = "systemFontSize"))]
    pub fn system_font_size(platform: Platform) -> f64 {
        platform.never()
    }

    /// `UIKit.UIFont.init()`.
    #[cfg_attr(rydshift, rydshift_tool::apple(init = "init()"))]
    pub fn new(platform: Platform) -> UiFont {
        platform.never()
    }
}

impl UiFont {
    /// `UIKit.UIFont.encode(with:)`.
    #[cfg_attr(rydshift, rydshift_tool::apple(method = "encode(with:)"))]
    pub fn encode(&self, coder: &NsCoder) {
        let _ = coder;
        match self.absent {}
    }

    /// `UIKit.UIFont.supportsSecureCoding`.
    #[cfg_attr(
        rydshift,
        rydshift_tool::apple(static_property = "supportsSecureCoding")
    )]
    pub fn supports_secure_coding(platform: Platform) -> bool {
        platform.never()
    }
}

/// `UIKit.UIFontDescriptor`.
#[cfg_attr(rydshift, rydshift_tool::apple(class = "UIKit.UIFontDescriptor"))]
pub struct UiFontDescriptor {
    pub(crate) absent: Absent,
}

impl Clone for UiFontDescriptor {
    #[cfg_attr(rydshift, rydshift_tool::apple(identity))]
    fn clone(&self) -> Self {
        match self.absent {}
    }
}

impl UiFontDescriptor {
    /// The value as a `ObjectiveC.NSObject`, a class it descends from.
    #[cfg_attr(rydshift, rydshift_tool::apple(upcast))]
    pub fn as_ns_object(&self) -> NsObject {
        match self.absent {}
    }

    /// The value, where `object` is a `UIKit.UIFontDescriptor`.
    #[cfg_attr(rydshift, rydshift_tool::apple(downcast))]
    pub fn downcast(object: &NsObject) -> Option<UiFontDescriptor> {
        let _ = object;
        None
    }

    /// Whether `other` is the same object.
    #[cfg_attr(rydshift, rydshift_tool::apple(identical))]
    pub fn identical(&self, other: &UiFontDescriptor) -> bool {
        let _ = other;
        match self.absent {}
    }
}
