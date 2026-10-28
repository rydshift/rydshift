// UIKit, the interface of iOS and Mac Catalyst.
//
// Written by `tooling/apple/` from the symbol graphs of Xcode build 17F42's SDKs:
// `pixi run generate:apple` writes it again; never edit it.

impl UiImageAsset {
    /// `UIKit.UIImageAsset.init()`.
    #[cfg_attr(rydshift, rydshift_tool::apple(init = "init()"))]
    pub fn new(platform: Platform) -> UiImageAsset {
        platform.never()
    }

    /// `UIKit.UIImageAsset.init(coder:)`.
    #[cfg_attr(rydshift, rydshift_tool::apple(init = "init(coder:)"))]
    pub fn with_coder(platform: Platform, coder: &NsCoder) -> Option<UiImageAsset> {
        let _ = coder;
        platform.never()
    }

    /// `UIKit.UIImageAsset.image(with:)`.
    #[cfg_attr(rydshift, rydshift_tool::apple(method = "image(with:)"))]
    pub fn image_with_ui_image_configuration(
        &self,
        configuration: &UiImageConfiguration,
    ) -> UiImage {
        let _ = configuration;
        match self.absent {}
    }

    /// `UIKit.UIImageAsset.register(_:with:)`.
    #[cfg_attr(rydshift, rydshift_tool::apple(method = "register(_:with:)"))]
    pub fn register_with_ui_image_configuration(
        &self,
        image: &UiImage,
        configuration: &UiImageConfiguration,
    ) {
        let _ = (image, configuration);
        match self.absent {}
    }

    /// `UIKit.UIImageAsset.unregisterImage(with:)`.
    #[cfg_attr(rydshift, rydshift_tool::apple(method = "unregisterImage(with:)"))]
    pub fn unregister_image(&self, configuration: &UiImageConfiguration) {
        let _ = configuration;
        match self.absent {}
    }

    /// `UIKit.UIImageAsset.image(with:)`.
    #[cfg_attr(rydshift, rydshift_tool::apple(method = "image(with:)"))]
    pub fn image_with_ui_trait_collection(&self, trait_collection: &UiTraitCollection) -> UiImage {
        let _ = trait_collection;
        match self.absent {}
    }

    /// `UIKit.UIImageAsset.register(_:with:)`.
    #[cfg_attr(rydshift, rydshift_tool::apple(method = "register(_:with:)"))]
    pub fn register_with_ui_trait_collection(
        &self,
        image: &UiImage,
        trait_collection: &UiTraitCollection,
    ) {
        let _ = (image, trait_collection);
        match self.absent {}
    }

    /// `UIKit.UIImageAsset.unregister(imageWith:)`.
    #[cfg_attr(rydshift, rydshift_tool::apple(method = "unregister(imageWith:)"))]
    pub fn unregister(&self, trait_collection: &UiTraitCollection) {
        let _ = trait_collection;
        match self.absent {}
    }

    /// `UIKit.UIImageAsset.encode(with:)`.
    #[cfg_attr(rydshift, rydshift_tool::apple(method = "encode(with:)"))]
    pub fn encode(&self, coder: &NsCoder) {
        let _ = coder;
        match self.absent {}
    }

    /// `UIKit.UIImageAsset.supportsSecureCoding`.
    #[cfg_attr(
        rydshift,
        rydshift_tool::apple(static_property = "supportsSecureCoding")
    )]
    pub fn supports_secure_coding(platform: Platform) -> bool {
        platform.never()
    }
}

/// `UIKit.UIImage.Configuration`.
#[cfg_attr(rydshift, rydshift_tool::apple(class = "UIKit.UIImage.Configuration"))]
pub struct UiImageConfiguration {
    pub(crate) absent: Absent,
}

impl Clone for UiImageConfiguration {
    #[cfg_attr(rydshift, rydshift_tool::apple(identity))]
    fn clone(&self) -> Self {
        match self.absent {}
    }
}

impl UiImageConfiguration {
    /// The value as a `ObjectiveC.NSObject`, a class it descends from.
    #[cfg_attr(rydshift, rydshift_tool::apple(upcast))]
    pub fn as_ns_object(&self) -> NsObject {
        match self.absent {}
    }

    /// The value, where `object` is a `UIKit.UIImage.Configuration`.
    #[cfg_attr(rydshift, rydshift_tool::apple(downcast))]
    pub fn downcast(object: &NsObject) -> Option<UiImageConfiguration> {
        let _ = object;
        None
    }

    /// Whether `other` is the same object.
    #[cfg_attr(rydshift, rydshift_tool::apple(identical))]
    pub fn identical(&self, other: &UiImageConfiguration) -> bool {
        let _ = other;
        match self.absent {}
    }
}

impl UiImageConfiguration {
    /// `UIKit.UIImage.Configuration.traitCollection`.
    #[cfg_attr(rydshift, rydshift_tool::apple(property = "traitCollection"))]
    pub fn trait_collection(&self) -> Option<UiTraitCollection> {
        match self.absent {}
    }

    /// `UIKit.UIImage.Configuration.locale`.
    #[cfg_attr(rydshift, rydshift_tool::apple(property = "locale"))]
    pub fn locale(&self) -> Option<Locale> {
        match self.absent {}
    }

    /// `UIKit.UIImage.Configuration.applying(_:)`.
    #[cfg_attr(rydshift, rydshift_tool::apple(method = "applying(_:)"))]
    pub fn applying(
        &self,
        other_configuration: Option<&UiImageConfiguration>,
    ) -> UiImageConfiguration {
        let _ = other_configuration;
        match self.absent {}
    }

    /// `UIKit.UIImage.Configuration.init(coder:)`.
    #[cfg_attr(rydshift, rydshift_tool::apple(init = "init(coder:)"))]
    pub fn with_coder(platform: Platform, coder: &NsCoder) -> Option<UiImageConfiguration> {
        let _ = coder;
        platform.never()
    }

    /// `UIKit.UIImage.Configuration.encode(with:)`.
    #[cfg_attr(rydshift, rydshift_tool::apple(method = "encode(with:)"))]
    pub fn encode(&self, coder: &NsCoder) {
        let _ = coder;
        match self.absent {}
    }

    /// `UIKit.UIImage.Configuration.supportsSecureCoding`.
    #[cfg_attr(
        rydshift,
        rydshift_tool::apple(static_property = "supportsSecureCoding")
    )]
    pub fn supports_secure_coding(platform: Platform) -> bool {
        platform.never()
    }
}

/// `UIKit.UIImage.DynamicRange`.
#[cfg_attr(rydshift, rydshift_tool::apple(raw = "UIKit.UIImage.DynamicRange"))]
#[derive(Clone, Copy, PartialEq, Eq, Hash, Debug)]
pub struct UiImageDynamicRange(pub isize);

impl UiImageDynamicRange {
    /// `UIKit.UIImage.DynamicRange.unspecified`.
    pub const UNSPECIFIED: UiImageDynamicRange = UiImageDynamicRange(-1);

    /// `UIKit.UIImage.DynamicRange.standard`.
    pub const STANDARD: UiImageDynamicRange = UiImageDynamicRange(0);

    /// `UIKit.UIImage.DynamicRange.constrainedHigh`.
    pub const CONSTRAINED_HIGH: UiImageDynamicRange = UiImageDynamicRange(1);

    /// `UIKit.UIImage.DynamicRange.high`.
    pub const HIGH: UiImageDynamicRange = UiImageDynamicRange(2);
}

/// `UIKit.UIImage.Orientation`.
#[cfg_attr(rydshift, rydshift_tool::apple(raw = "UIKit.UIImage.Orientation"))]
#[derive(Clone, Copy, PartialEq, Eq, Hash, Debug)]
pub struct UiImageOrientation(pub isize);

impl UiImageOrientation {
    /// `UIKit.UIImage.Orientation.up`.
    pub const UP: UiImageOrientation = UiImageOrientation(0);

    /// `UIKit.UIImage.Orientation.down`.
    pub const DOWN: UiImageOrientation = UiImageOrientation(1);

    /// `UIKit.UIImage.Orientation.left`.
    pub const LEFT: UiImageOrientation = UiImageOrientation(2);

    /// `UIKit.UIImage.Orientation.right`.
    pub const RIGHT: UiImageOrientation = UiImageOrientation(3);

    /// `UIKit.UIImage.Orientation.upMirrored`.
    pub const UP_MIRRORED: UiImageOrientation = UiImageOrientation(4);

    /// `UIKit.UIImage.Orientation.downMirrored`.
    pub const DOWN_MIRRORED: UiImageOrientation = UiImageOrientation(5);

    /// `UIKit.UIImage.Orientation.leftMirrored`.
    pub const LEFT_MIRRORED: UiImageOrientation = UiImageOrientation(6);

    /// `UIKit.UIImage.Orientation.rightMirrored`.
    pub const RIGHT_MIRRORED: UiImageOrientation = UiImageOrientation(7);
}
