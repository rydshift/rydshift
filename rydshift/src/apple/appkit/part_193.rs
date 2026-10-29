// AppKit, the Mac's interface.
//
// Written by `tooling/apple/` from the symbol graphs of Xcode build 17F42's SDKs:
// `pixi run generate:apple` writes it again; never edit it.

impl NsFontCollectionName {
    /// `AppKit.NSFontCollection.Name.init(_:)`.
    #[cfg_attr(rydshift, rydshift_tool::apple(init = "init(_:)"))]
    pub fn new(platform: Platform, raw_value: &str) -> NsFontCollectionName {
        let _ = raw_value;
        platform.never()
    }

    /// `AppKit.NSFontCollection.Name.init(rawValue:)`.
    #[cfg_attr(rydshift, rydshift_tool::apple(init = "init(rawValue:)"))]
    pub fn with_raw_value(platform: Platform, raw_value: &str) -> NsFontCollectionName {
        let _ = raw_value;
        platform.never()
    }

    /// `AppKit.NSFontCollection.Name.allFonts`.
    #[cfg_attr(rydshift, rydshift_tool::apple(static_property = "allFonts"))]
    pub fn all_fonts(platform: Platform) -> NsFontCollectionName {
        platform.never()
    }

    /// `AppKit.NSFontCollection.Name.user`.
    #[cfg_attr(rydshift, rydshift_tool::apple(static_property = "user"))]
    pub fn user(platform: Platform) -> NsFontCollectionName {
        platform.never()
    }

    /// `AppKit.NSFontCollection.Name.favorites`.
    #[cfg_attr(rydshift, rydshift_tool::apple(static_property = "favorites"))]
    pub fn favorites(platform: Platform) -> NsFontCollectionName {
        platform.never()
    }

    /// `AppKit.NSFontCollection.Name.recentlyUsed`.
    #[cfg_attr(rydshift, rydshift_tool::apple(static_property = "recentlyUsed"))]
    pub fn recently_used(platform: Platform) -> NsFontCollectionName {
        platform.never()
    }
}

/// `AppKit.NSFontCollectionOptions`.
#[cfg_attr(
    rydshift,
    rydshift_tool::apple(raw = "AppKit.NSFontCollectionOptions", options)
)]
#[derive(Clone, Copy, PartialEq, Eq, Hash, Debug)]
pub struct NsFontCollectionOptions(pub usize);

impl std::ops::BitOr for NsFontCollectionOptions {
    type Output = NsFontCollectionOptions;

    fn bitor(self, other: NsFontCollectionOptions) -> NsFontCollectionOptions {
        NsFontCollectionOptions(self.0 | other.0)
    }
}

impl NsFontCollectionOptions {
    /// `AppKit.NSFontCollectionOptions.applicationOnlyMask`.
    pub const APPLICATION_ONLY_MASK: NsFontCollectionOptions = NsFontCollectionOptions(1);
}

/// `AppKit.NSFontCollection.UserInfoKey`.
#[cfg_attr(
    rydshift,
    rydshift_tool::apple(structure = "AppKit.NSFontCollection.UserInfoKey")
)]
pub struct NsFontCollectionUserInfoKey {
    pub(crate) absent: Absent,
}

impl Clone for NsFontCollectionUserInfoKey {
    #[cfg_attr(rydshift, rydshift_tool::apple(identity))]
    fn clone(&self) -> Self {
        match self.absent {}
    }
}

impl NsFontCollectionUserInfoKey {
    /// `AppKit.NSFontCollection.UserInfoKey.init(rawValue:)`.
    #[cfg_attr(rydshift, rydshift_tool::apple(init = "init(rawValue:)"))]
    pub fn with_raw_value(platform: Platform, raw_value: &str) -> NsFontCollectionUserInfoKey {
        let _ = raw_value;
        platform.never()
    }
}

/// `AppKit.NSFontCollection.Visibility`.
#[cfg_attr(
    rydshift,
    rydshift_tool::apple(raw = "AppKit.NSFontCollection.Visibility", options)
)]
#[derive(Clone, Copy, PartialEq, Eq, Hash, Debug)]
pub struct NsFontCollectionVisibility(pub usize);

impl std::ops::BitOr for NsFontCollectionVisibility {
    type Output = NsFontCollectionVisibility;

    fn bitor(self, other: NsFontCollectionVisibility) -> NsFontCollectionVisibility {
        NsFontCollectionVisibility(self.0 | other.0)
    }
}

impl NsFontCollectionVisibility {
    /// `AppKit.NSFontCollection.Visibility.process`.
    pub const PROCESS: NsFontCollectionVisibility = NsFontCollectionVisibility(1);

    /// `AppKit.NSFontCollection.Visibility.user`.
    pub const USER: NsFontCollectionVisibility = NsFontCollectionVisibility(2);

    /// `AppKit.NSFontCollection.Visibility.computer`.
    pub const COMPUTER: NsFontCollectionVisibility = NsFontCollectionVisibility(4);
}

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
        symbolic_traits: NsFontDescriptorSymbolicTraits,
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
