// UIKit, the interface of iOS and Mac Catalyst.
//
// Written by `tooling/apple/` from the symbol graphs of Xcode build 17F42's SDKs:
// `pixi run generate:apple` writes it again; never edit it.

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

impl UiFontDescriptor {
    /// `UIKit.UIFontDescriptor.withSize(_:)`.
    #[cfg_attr(rydshift, rydshift_tool::apple(method = "withSize(_:)"))]
    pub fn with_size(&self, new_point_size: f64) -> UiFontDescriptor {
        let _ = new_point_size;
        match self.absent {}
    }

    /// `UIKit.UIFontDescriptor.withMatrix(_:)`.
    #[cfg_attr(
        rydshift,
        rydshift_tool::apple(method = "withMatrix(_:)", available = "iOS 18.0")
    )]
    pub fn with_matrix(&self, matrix: CgAffineTransform) -> UiFontDescriptor {
        let _ = matrix;
        match self.absent {}
    }

    /// `UIKit.UIFontDescriptor.withFace(_:)`.
    #[cfg_attr(rydshift, rydshift_tool::apple(method = "withFace(_:)"))]
    pub fn with_face(&self, new_face: &str) -> UiFontDescriptor {
        let _ = new_face;
        match self.absent {}
    }

    /// `UIKit.UIFontDescriptor.withFamily(_:)`.
    #[cfg_attr(rydshift, rydshift_tool::apple(method = "withFamily(_:)"))]
    pub fn with_family(&self, new_family: &str) -> UiFontDescriptor {
        let _ = new_family;
        match self.absent {}
    }

    /// `UIKit.UIFontDescriptor.withSymbolicTraits(_:)`.
    #[cfg_attr(rydshift, rydshift_tool::apple(method = "withSymbolicTraits(_:)"))]
    pub fn with_symbolic_traits(
        &self,
        symbolic_traits: UiFontDescriptorSymbolicTraits,
    ) -> Option<UiFontDescriptor> {
        let _ = symbolic_traits;
        match self.absent {}
    }

    /// `UIKit.UIFontDescriptor.withDesign(_:)`.
    #[cfg_attr(rydshift, rydshift_tool::apple(method = "withDesign(_:)"))]
    pub fn with_design(&self, design: &UiFontDescriptorSystemDesign) -> Option<UiFontDescriptor> {
        let _ = design;
        match self.absent {}
    }

    /// `UIKit.UIFontDescriptor.encode(with:)`.
    #[cfg_attr(rydshift, rydshift_tool::apple(method = "encode(with:)"))]
    pub fn encode(&self, coder: &NsCoder) {
        let _ = coder;
        match self.absent {}
    }

    /// `UIKit.UIFontDescriptor.supportsSecureCoding`.
    #[cfg_attr(
        rydshift,
        rydshift_tool::apple(static_property = "supportsSecureCoding")
    )]
    pub fn supports_secure_coding(platform: Platform) -> bool {
        platform.never()
    }
}

/// `UIKit.UIFontDescriptor.AttributeName`.
#[cfg_attr(
    rydshift,
    rydshift_tool::apple(structure = "UIKit.UIFontDescriptor.AttributeName")
)]
pub struct UiFontDescriptorAttributeName {
    pub(crate) absent: Absent,
}

impl Clone for UiFontDescriptorAttributeName {
    #[cfg_attr(rydshift, rydshift_tool::apple(identity))]
    fn clone(&self) -> Self {
        match self.absent {}
    }
}
