// UIKit, the interface of iOS and Mac Catalyst.
//
// Written by `tooling/apple/` from the symbol graphs of Xcode build 17F42's SDKs:
// `pixi run generate:apple` writes it again; never edit it.

impl UiImageReader {
    /// `UIKit.UIImageReader.default`.
    #[cfg_attr(rydshift, rydshift_tool::apple(static_property = "default"))]
    pub fn default(platform: Platform) -> UiImageReader {
        platform.never()
    }

    /// `UIKit.UIImageReader.init(configuration:)`.
    #[cfg_attr(rydshift, rydshift_tool::apple(init = "init(configuration:)"))]
    pub fn with_configuration(
        platform: Platform,
        configuration: &UiImageReaderConfiguration,
    ) -> UiImageReader {
        let _ = configuration;
        platform.never()
    }

    /// `UIKit.UIImageReader.configuration`.
    #[cfg_attr(rydshift, rydshift_tool::apple(property = "configuration"))]
    pub fn configuration(&self) -> UiImageReaderConfiguration {
        match self.absent {}
    }

    /// `UIKit.UIImageReader.image(contentsOf:)`.
    #[cfg_attr(rydshift, rydshift_tool::apple(method = "image(contentsOf:)"))]
    pub fn image_contents_of(&self, file_url: &Url) -> Option<UiImage> {
        let _ = file_url;
        match self.absent {}
    }

    /// `UIKit.UIImageReader.image(data:)`.
    #[cfg_attr(rydshift, rydshift_tool::apple(method = "image(data:)"))]
    pub fn image_data(&self, data: &[u8]) -> Option<UiImage> {
        let _ = data;
        match self.absent {}
    }
}

/// `UIKit.UIImageReader.Configuration`.
#[cfg_attr(
    rydshift,
    rydshift_tool::apple(structure = "UIKit.UIImageReader.Configuration")
)]
pub struct UiImageReaderConfiguration {
    pub(crate) absent: Absent,
}

impl Clone for UiImageReaderConfiguration {
    #[cfg_attr(rydshift, rydshift_tool::apple(identity))]
    fn clone(&self) -> Self {
        match self.absent {}
    }
}

impl UiImageReaderConfiguration {
    /// `UIKit.UIImageReader.Configuration.prefersHighDynamicRange`.
    #[cfg_attr(rydshift, rydshift_tool::apple(property = "prefersHighDynamicRange"))]
    pub fn prefers_high_dynamic_range(&self) -> bool {
        match self.absent {}
    }

    /// Sets `UIKit.UIImageReader.Configuration.prefersHighDynamicRange`.
    #[cfg_attr(
        rydshift,
        rydshift_tool::apple(property = "prefersHighDynamicRange", set)
    )]
    pub fn set_prefers_high_dynamic_range(&mut self, value: bool) {
        let _ = value;
        match self.absent {}
    }

    /// `UIKit.UIImageReader.Configuration.preparesImagesForDisplay`.
    #[cfg_attr(rydshift, rydshift_tool::apple(property = "preparesImagesForDisplay"))]
    pub fn prepares_images_for_display(&self) -> bool {
        match self.absent {}
    }

    /// Sets `UIKit.UIImageReader.Configuration.preparesImagesForDisplay`.
    #[cfg_attr(
        rydshift,
        rydshift_tool::apple(property = "preparesImagesForDisplay", set)
    )]
    pub fn set_prepares_images_for_display(&mut self, value: bool) {
        let _ = value;
        match self.absent {}
    }

    /// `UIKit.UIImageReader.Configuration.preferredThumbnailSize`.
    #[cfg_attr(rydshift, rydshift_tool::apple(property = "preferredThumbnailSize"))]
    pub fn preferred_thumbnail_size(&self) -> CgSize {
        match self.absent {}
    }

    /// Sets `UIKit.UIImageReader.Configuration.preferredThumbnailSize`.
    #[cfg_attr(
        rydshift,
        rydshift_tool::apple(property = "preferredThumbnailSize", set)
    )]
    pub fn set_preferred_thumbnail_size(&mut self, value: CgSize) {
        let _ = value;
        match self.absent {}
    }

    /// `UIKit.UIImageReader.Configuration.pixelsPerInch`.
    #[cfg_attr(rydshift, rydshift_tool::apple(property = "pixelsPerInch"))]
    pub fn pixels_per_inch(&self) -> f64 {
        match self.absent {}
    }

    /// Sets `UIKit.UIImageReader.Configuration.pixelsPerInch`.
    #[cfg_attr(rydshift, rydshift_tool::apple(property = "pixelsPerInch", set))]
    pub fn set_pixels_per_inch(&mut self, value: f64) {
        let _ = value;
        match self.absent {}
    }

    /// `UIKit.UIImageReader.Configuration.init()`.
    #[cfg_attr(rydshift, rydshift_tool::apple(init = "init()"))]
    pub fn new(platform: Platform) -> UiImageReaderConfiguration {
        platform.never()
    }
}

/// `UIKit.UIImage.RenderingMode`.
#[cfg_attr(rydshift, rydshift_tool::apple(raw = "UIKit.UIImage.RenderingMode"))]
#[derive(Clone, Copy, PartialEq, Eq, Hash, Debug)]
pub struct UiImageRenderingMode(pub isize);

impl UiImageRenderingMode {
    /// `UIKit.UIImage.RenderingMode.automatic`.
    pub const AUTOMATIC: UiImageRenderingMode = UiImageRenderingMode(0);

    /// `UIKit.UIImage.RenderingMode.alwaysOriginal`.
    pub const ALWAYS_ORIGINAL: UiImageRenderingMode = UiImageRenderingMode(1);

    /// `UIKit.UIImage.RenderingMode.alwaysTemplate`.
    pub const ALWAYS_TEMPLATE: UiImageRenderingMode = UiImageRenderingMode(2);
}

/// `UIKit.UIImage.ResizingMode`.
#[cfg_attr(rydshift, rydshift_tool::apple(raw = "UIKit.UIImage.ResizingMode"))]
#[derive(Clone, Copy, PartialEq, Eq, Hash, Debug)]
pub struct UiImageResizingMode(pub isize);

impl UiImageResizingMode {
    /// `UIKit.UIImage.ResizingMode.tile`.
    pub const TILE: UiImageResizingMode = UiImageResizingMode(1);

    /// `UIKit.UIImage.ResizingMode.stretch`.
    pub const STRETCH: UiImageResizingMode = UiImageResizingMode(0);
}

/// `UIKit.UIImage.SymbolConfiguration`.
#[cfg_attr(
    rydshift,
    rydshift_tool::apple(class = "UIKit.UIImage.SymbolConfiguration")
)]
pub struct UiImageSymbolConfiguration {
    pub(crate) absent: Absent,
}

impl Clone for UiImageSymbolConfiguration {
    #[cfg_attr(rydshift, rydshift_tool::apple(identity))]
    fn clone(&self) -> Self {
        match self.absent {}
    }
}

impl UiImageSymbolConfiguration {
    /// The value as a `UIKit.UIImage.Configuration`, a class it descends from.
    #[cfg_attr(rydshift, rydshift_tool::apple(upcast))]
    pub fn as_ui_image_configuration(&self) -> UiImageConfiguration {
        match self.absent {}
    }

    /// The value as a `ObjectiveC.NSObject`, a class it descends from.
    #[cfg_attr(rydshift, rydshift_tool::apple(upcast))]
    pub fn as_ns_object(&self) -> NsObject {
        match self.absent {}
    }

    /// The value, where `object` is a `UIKit.UIImage.SymbolConfiguration`.
    #[cfg_attr(rydshift, rydshift_tool::apple(downcast))]
    pub fn downcast(object: &NsObject) -> Option<UiImageSymbolConfiguration> {
        let _ = object;
        None
    }

    /// Whether `other` is the same object.
    #[cfg_attr(rydshift, rydshift_tool::apple(identical))]
    pub fn identical(&self, other: &UiImageSymbolConfiguration) -> bool {
        let _ = other;
        match self.absent {}
    }
}
