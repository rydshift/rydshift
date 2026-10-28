// UIKit, the interface of iOS and Mac Catalyst.
//
// Written by `tooling/apple/` from the symbol graphs of Xcode build 17F42's SDKs:
// `pixi run generate:apple` writes it again; never edit it.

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

impl UiFontDescriptor {
    /// `UIKit.UIFontDescriptor.init()`.
    #[cfg_attr(rydshift, rydshift_tool::apple(init = "init()"))]
    pub fn new(platform: Platform) -> UiFontDescriptor {
        platform.never()
    }

    /// `UIKit.UIFontDescriptor.init(coder:)`.
    #[cfg_attr(rydshift, rydshift_tool::apple(init = "init(coder:)"))]
    pub fn with_coder(platform: Platform, coder: &NsCoder) -> Option<UiFontDescriptor> {
        let _ = coder;
        platform.never()
    }

    /// `UIKit.UIFontDescriptor.postscriptName`.
    #[cfg_attr(rydshift, rydshift_tool::apple(property = "postscriptName"))]
    pub fn postscript_name(&self) -> String {
        match self.absent {}
    }

    /// `UIKit.UIFontDescriptor.pointSize`.
    #[cfg_attr(rydshift, rydshift_tool::apple(property = "pointSize"))]
    pub fn point_size(&self) -> f64 {
        match self.absent {}
    }

    /// `UIKit.UIFontDescriptor.matrix`.
    #[cfg_attr(
        rydshift,
        rydshift_tool::apple(property = "matrix", available = "iOS 18.0")
    )]
    pub fn matrix(&self) -> CgAffineTransform {
        match self.absent {}
    }

    /// `UIKit.UIFontDescriptor.symbolicTraits`.
    #[cfg_attr(rydshift, rydshift_tool::apple(property = "symbolicTraits"))]
    pub fn symbolic_traits(&self) -> UiFontDescriptorSymbolicTraits {
        match self.absent {}
    }

    /// `UIKit.UIFontDescriptor.init(name:size:)`.
    #[cfg_attr(rydshift, rydshift_tool::apple(init = "init(name:size:)"))]
    pub fn with_name_size(platform: Platform, font_name: &str, size: f64) -> UiFontDescriptor {
        let _ = (font_name, size);
        platform.never()
    }

    /// `UIKit.UIFontDescriptor.init(name:matrix:)`.
    #[cfg_attr(rydshift, rydshift_tool::apple(init = "init(name:matrix:)"))]
    pub fn with_name_matrix(
        platform: Platform,
        font_name: &str,
        matrix: CgAffineTransform,
    ) -> UiFontDescriptor {
        let _ = (font_name, matrix);
        platform.never()
    }

    /// `UIKit.UIFontDescriptor.preferredFontDescriptor(withTextStyle:)`.
    #[cfg_attr(
        rydshift,
        rydshift_tool::apple(static_method = "preferredFontDescriptor(withTextStyle:)")
    )]
    pub fn preferred_font_descriptor_with_text_style(
        platform: Platform,
        style: &UiFontTextStyle,
    ) -> UiFontDescriptor {
        let _ = style;
        platform.never()
    }

    /// `UIKit.UIFontDescriptor.preferredFontDescriptor(withTextStyle:compatibleWith:)`.
    #[cfg_attr(
        rydshift,
        rydshift_tool::apple(
            static_method = "preferredFontDescriptor(withTextStyle:compatibleWith:)"
        )
    )]
    pub fn preferred_font_descriptor_with_text_style_compatible_with(
        platform: Platform,
        style: &UiFontTextStyle,
        trait_collection: Option<&UiTraitCollection>,
    ) -> UiFontDescriptor {
        let _ = (style, trait_collection);
        platform.never()
    }
}
