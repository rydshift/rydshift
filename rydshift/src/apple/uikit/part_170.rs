// UIKit, the interface of iOS and Mac Catalyst.
//
// Written by `tooling/apple/` from the symbol graphs of Xcode build 17F42's SDKs:
// `pixi run generate:apple` writes it again; never edit it.

impl UiImage {
    /// `UIKit.UIImage.checkmark`.
    #[cfg_attr(rydshift, rydshift_tool::apple(static_property = "checkmark"))]
    pub fn checkmark(platform: Platform) -> UiImage {
        platform.never()
    }

    /// `UIKit.UIImage.strokedCheckmark`.
    #[cfg_attr(rydshift, rydshift_tool::apple(static_property = "strokedCheckmark"))]
    pub fn stroked_checkmark(platform: Platform) -> UiImage {
        platform.never()
    }

    /// `UIKit.UIImage.stretchableImage(withLeftCapWidth:topCapHeight:)`.
    #[cfg_attr(
        rydshift,
        rydshift_tool::apple(method = "stretchableImage(withLeftCapWidth:topCapHeight:)")
    )]
    pub fn stretchable_image(&self, left_cap_width: isize, top_cap_height: isize) -> UiImage {
        let _ = (left_cap_width, top_cap_height);
        match self.absent {}
    }

    /// `UIKit.UIImage.leftCapWidth`.
    #[cfg_attr(rydshift, rydshift_tool::apple(property = "leftCapWidth"))]
    pub fn left_cap_width(&self) -> isize {
        match self.absent {}
    }

    /// `UIKit.UIImage.topCapHeight`.
    #[cfg_attr(rydshift, rydshift_tool::apple(property = "topCapHeight"))]
    pub fn top_cap_height(&self) -> isize {
        match self.absent {}
    }

    /// `UIKit.UIImage.pngData()`.
    #[cfg_attr(rydshift, rydshift_tool::apple(method = "pngData()"))]
    pub fn png_data(&self) -> Option<Vec<u8>> {
        match self.absent {}
    }

    /// `UIKit.UIImage.jpegData(compressionQuality:)`.
    #[cfg_attr(
        rydshift,
        rydshift_tool::apple(method = "jpegData(compressionQuality:)")
    )]
    pub fn jpeg_data(&self, compression_quality: f64) -> Option<Vec<u8>> {
        let _ = compression_quality;
        match self.absent {}
    }

    /// `UIKit.UIImage.heicData()`.
    #[cfg_attr(rydshift, rydshift_tool::apple(method = "heicData()"))]
    pub fn heic_data(&self) -> Option<Vec<u8>> {
        match self.absent {}
    }

    /// `UIKit.UIImage.init()`.
    #[cfg_attr(rydshift, rydshift_tool::apple(init = "init()"))]
    pub fn new(platform: Platform) -> UiImage {
        platform.never()
    }
}

/// `UIKit.UIImageAsset`.
#[cfg_attr(rydshift, rydshift_tool::apple(class = "UIKit.UIImageAsset"))]
pub struct UiImageAsset {
    pub(crate) absent: Absent,
}

impl Clone for UiImageAsset {
    #[cfg_attr(rydshift, rydshift_tool::apple(identity))]
    fn clone(&self) -> Self {
        match self.absent {}
    }
}

impl UiImageAsset {
    /// The value as a `ObjectiveC.NSObject`, a class it descends from.
    #[cfg_attr(rydshift, rydshift_tool::apple(upcast))]
    pub fn as_ns_object(&self) -> NsObject {
        match self.absent {}
    }

    /// The value, where `object` is a `UIKit.UIImageAsset`.
    #[cfg_attr(rydshift, rydshift_tool::apple(downcast))]
    pub fn downcast(object: &NsObject) -> Option<UiImageAsset> {
        let _ = object;
        None
    }

    /// Whether `other` is the same object.
    #[cfg_attr(rydshift, rydshift_tool::apple(identical))]
    pub fn identical(&self, other: &UiImageAsset) -> bool {
        let _ = other;
        match self.absent {}
    }
}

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
