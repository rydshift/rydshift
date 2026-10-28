// AppKit, the Mac's interface.
//
// Written by `tooling/apple/` from the symbol graphs of Xcode build 17F42's SDKs:
// `pixi run generate:apple` writes it again; never edit it.

/// `AppKit.NSFontDescriptor`.
#[cfg_attr(rydshift, rydshift_tool::apple(class = "AppKit.NSFontDescriptor"))]
pub struct NsFontDescriptor {
    pub(crate) absent: Absent,
}

impl Clone for NsFontDescriptor {
    #[cfg_attr(rydshift, rydshift_tool::apple(identity))]
    fn clone(&self) -> Self {
        match self.absent {}
    }
}

impl NsFontDescriptor {
    /// The value as a `ObjectiveC.NSObject`, a class it descends from.
    #[cfg_attr(rydshift, rydshift_tool::apple(upcast))]
    pub fn as_ns_object(&self) -> NsObject {
        match self.absent {}
    }

    /// The value, where `object` is a `AppKit.NSFontDescriptor`.
    #[cfg_attr(rydshift, rydshift_tool::apple(downcast))]
    pub fn downcast(object: &NsObject) -> Option<NsFontDescriptor> {
        let _ = object;
        None
    }

    /// Whether `other` is the same object.
    #[cfg_attr(rydshift, rydshift_tool::apple(identical))]
    pub fn identical(&self, other: &NsFontDescriptor) -> bool {
        let _ = other;
        match self.absent {}
    }
}

impl NsFontDescriptor {
    /// `AppKit.NSFontDescriptor.postscriptName`.
    #[cfg_attr(rydshift, rydshift_tool::apple(property = "postscriptName"))]
    pub fn postscript_name(&self) -> Option<String> {
        match self.absent {}
    }

    /// `AppKit.NSFontDescriptor.pointSize`.
    #[cfg_attr(rydshift, rydshift_tool::apple(property = "pointSize"))]
    pub fn point_size(&self) -> f64 {
        match self.absent {}
    }

    /// `AppKit.NSFontDescriptor.matrix`.
    #[cfg_attr(rydshift, rydshift_tool::apple(property = "matrix"))]
    pub fn matrix(&self) -> Option<AffineTransform> {
        match self.absent {}
    }

    /// `AppKit.NSFontDescriptor.symbolicTraits`.
    #[cfg_attr(rydshift, rydshift_tool::apple(property = "symbolicTraits"))]
    pub fn symbolic_traits(&self) -> NsFontDescriptorSymbolicTraits {
        match self.absent {}
    }

    /// `AppKit.NSFontDescriptor.requiresFontAssetRequest`.
    #[cfg_attr(rydshift, rydshift_tool::apple(property = "requiresFontAssetRequest"))]
    pub fn requires_font_asset_request(&self) -> bool {
        match self.absent {}
    }

    /// `AppKit.NSFontDescriptor.init(name:size:)`.
    #[cfg_attr(rydshift, rydshift_tool::apple(init = "init(name:size:)"))]
    pub fn with_name_size(platform: Platform, font_name: &str, size: f64) -> NsFontDescriptor {
        let _ = (font_name, size);
        platform.never()
    }

    /// `AppKit.NSFontDescriptor.init(name:matrix:)`.
    #[cfg_attr(rydshift, rydshift_tool::apple(init = "init(name:matrix:)"))]
    pub fn with_name_matrix(
        platform: Platform,
        font_name: &str,
        matrix: &AffineTransform,
    ) -> NsFontDescriptor {
        let _ = (font_name, matrix);
        platform.never()
    }

    /// `AppKit.NSFontDescriptor.withSymbolicTraits(_:)`.
    #[cfg_attr(rydshift, rydshift_tool::apple(method = "withSymbolicTraits(_:)"))]
    pub fn with_symbolic_traits(
        &self,
        symbolic_traits: &NsFontDescriptorSymbolicTraits,
    ) -> NsFontDescriptor {
        let _ = symbolic_traits;
        match self.absent {}
    }

    /// `AppKit.NSFontDescriptor.withSize(_:)`.
    #[cfg_attr(rydshift, rydshift_tool::apple(method = "withSize(_:)"))]
    pub fn with_size(&self, new_point_size: f64) -> NsFontDescriptor {
        let _ = new_point_size;
        match self.absent {}
    }

    /// `AppKit.NSFontDescriptor.withMatrix(_:)`.
    #[cfg_attr(rydshift, rydshift_tool::apple(method = "withMatrix(_:)"))]
    pub fn with_matrix(&self, matrix: &AffineTransform) -> NsFontDescriptor {
        let _ = matrix;
        match self.absent {}
    }
}

impl NsFontDescriptor {
    /// `AppKit.NSFontDescriptor.withFace(_:)`.
    #[cfg_attr(rydshift, rydshift_tool::apple(method = "withFace(_:)"))]
    pub fn with_face(&self, new_face: &str) -> NsFontDescriptor {
        let _ = new_face;
        match self.absent {}
    }

    /// `AppKit.NSFontDescriptor.withFamily(_:)`.
    #[cfg_attr(rydshift, rydshift_tool::apple(method = "withFamily(_:)"))]
    pub fn with_family(&self, new_family: &str) -> NsFontDescriptor {
        let _ = new_family;
        match self.absent {}
    }

    /// `AppKit.NSFontDescriptor.withDesign(_:)`.
    #[cfg_attr(rydshift, rydshift_tool::apple(method = "withDesign(_:)"))]
    pub fn with_design(&self, design: &NsFontDescriptorSystemDesign) -> Option<NsFontDescriptor> {
        let _ = design;
        match self.absent {}
    }

    /// `AppKit.NSFontDescriptor.init(coder:)`.
    #[cfg_attr(rydshift, rydshift_tool::apple(init = "init(coder:)"))]
    pub fn with_coder(platform: Platform, coder: &NsCoder) -> Option<NsFontDescriptor> {
        let _ = coder;
        platform.never()
    }

    /// `AppKit.NSFontDescriptor.init()`.
    #[cfg_attr(rydshift, rydshift_tool::apple(init = "init()"))]
    pub fn new(platform: Platform) -> NsFontDescriptor {
        platform.never()
    }

    /// `AppKit.NSFontDescriptor.encode(with:)`.
    #[cfg_attr(rydshift, rydshift_tool::apple(method = "encode(with:)"))]
    pub fn encode(&self, coder: &NsCoder) {
        let _ = coder;
        match self.absent {}
    }

    /// `AppKit.NSFontDescriptor.supportsSecureCoding`.
    #[cfg_attr(
        rydshift,
        rydshift_tool::apple(static_property = "supportsSecureCoding")
    )]
    pub fn supports_secure_coding(platform: Platform) -> bool {
        platform.never()
    }
}

/// `AppKit.NSFontDescriptor.AttributeName`.
#[cfg_attr(
    rydshift,
    rydshift_tool::apple(structure = "AppKit.NSFontDescriptor.AttributeName")
)]
pub struct NsFontDescriptorAttributeName {
    pub(crate) absent: Absent,
}

impl Clone for NsFontDescriptorAttributeName {
    #[cfg_attr(rydshift, rydshift_tool::apple(identity))]
    fn clone(&self) -> Self {
        match self.absent {}
    }
}
