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

    /// `UIKit.UIImage.accessibilityIdentifier`.
    #[cfg_attr(
        rydshift,
        rydshift_tool::apple(property = "accessibilityIdentifier", main_actor)
    )]
    pub fn accessibility_identifier(&self, main: MainThread) -> Option<String> {
        main.never()
    }
}

impl UiImage {
    /// Sets `UIKit.UIImage.accessibilityIdentifier`.
    #[cfg_attr(
        rydshift,
        rydshift_tool::apple(property = "accessibilityIdentifier", set, main_actor)
    )]
    pub fn set_accessibility_identifier(&self, main: MainThread, value: Option<&str>) {
        let _ = value;
        main.never()
    }

    /// `UIKit.UIImage.preferredPresentationSizeForItemProvider`.
    #[cfg_attr(
        rydshift,
        rydshift_tool::apple(property = "preferredPresentationSizeForItemProvider", main_actor)
    )]
    pub fn preferred_presentation_size_for_item_provider(&self, main: MainThread) -> CgSize {
        main.never()
    }

    /// `UIKit.UIImage.encode(with:)`.
    #[cfg_attr(rydshift, rydshift_tool::apple(method = "encode(with:)"))]
    pub fn encode(&self, coder: &NsCoder) {
        let _ = coder;
        match self.absent {}
    }

    /// `UIKit.UIImage.readableTypeIdentifiersForItemProvider`.
    #[cfg_attr(
        rydshift,
        rydshift_tool::apple(static_property = "readableTypeIdentifiersForItemProvider")
    )]
    pub fn readable_type_identifiers_for_item_provider(platform: Platform) -> Vec<String> {
        platform.never()
    }

    /// `UIKit.UIImage.object(withItemProviderData:typeIdentifier:)`.
    #[cfg_attr(
        rydshift,
        rydshift_tool::apple(
            static_method = "object(withItemProviderData:typeIdentifier:)",
            throws
        )
    )]
    pub fn object(
        platform: Platform,
        data: &[u8],
        type_identifier: &str,
    ) -> Result<UiImage, Error> {
        let _ = (data, type_identifier);
        platform.never()
    }

    /// `UIKit.UIImage.writableTypeIdentifiersForItemProvider`.
    #[cfg_attr(
        rydshift,
        rydshift_tool::apple(static_property = "writableTypeIdentifiersForItemProvider")
    )]
    pub fn writable_type_identifiers_for_item_provider(platform: Platform) -> Vec<String> {
        platform.never()
    }

    /// `UIKit.UIImage.itemProviderVisibilityForRepresentation(withTypeIdentifier:)`.
    #[cfg_attr(
        rydshift,
        rydshift_tool::apple(
            static_method = "itemProviderVisibilityForRepresentation(withTypeIdentifier:)"
        )
    )]
    pub fn item_provider_visibility_for_representation(
        platform: Platform,
        type_identifier: &str,
    ) -> NsItemProviderRepresentationVisibility {
        let _ = type_identifier;
        platform.never()
    }

    /// `UIKit.UIImage.supportsSecureCoding`.
    #[cfg_attr(
        rydshift,
        rydshift_tool::apple(static_property = "supportsSecureCoding")
    )]
    pub fn supports_secure_coding(platform: Platform) -> bool {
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
