// UIKit, the interface of iOS and Mac Catalyst.
//
// Written by `tooling/apple/` from the symbol graphs of Xcode build 17F42's SDKs:
// `pixi run generate:apple` writes it again; never edit it.

/// `UIKit.UIImagePickerController.QualityType`.
#[cfg_attr(
    rydshift,
    rydshift_tool::apple(cases = "UIKit.UIImagePickerController.QualityType")
)]
#[derive(Clone, Copy, PartialEq, Eq, Hash, Debug)]
pub enum UiImagePickerControllerQualityType {
    #[cfg_attr(rydshift, rydshift_tool::apple(case = "typeHigh"))]
    TypeHigh,
    #[cfg_attr(rydshift, rydshift_tool::apple(case = "typeMedium"))]
    TypeMedium,
    #[cfg_attr(rydshift, rydshift_tool::apple(case = "typeLow"))]
    TypeLow,
    #[cfg_attr(rydshift, rydshift_tool::apple(case = "type640x480"))]
    Type640X480,
    #[cfg_attr(rydshift, rydshift_tool::apple(case = "typeIFrame1280x720"))]
    TypeIFrame1280X720,
    #[cfg_attr(rydshift, rydshift_tool::apple(case = "typeIFrame960x540"))]
    TypeIFrame960X540,
}

/// `UIKit.UIImagePickerController.SourceType`.
#[cfg_attr(
    rydshift,
    rydshift_tool::apple(cases = "UIKit.UIImagePickerController.SourceType")
)]
#[derive(Clone, Copy, PartialEq, Eq, Hash, Debug)]
pub enum UiImagePickerControllerSourceType {
    #[cfg_attr(rydshift, rydshift_tool::apple(case = "camera"))]
    Camera,
}

/// `UIKit.UIImageReader`.
#[cfg_attr(rydshift, rydshift_tool::apple(structure = "UIKit.UIImageReader"))]
pub struct UiImageReader {
    pub(crate) absent: Absent,
}

impl Clone for UiImageReader {
    #[cfg_attr(rydshift, rydshift_tool::apple(identity))]
    fn clone(&self) -> Self {
        match self.absent {}
    }
}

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
#[cfg_attr(rydshift, rydshift_tool::apple(cases = "UIKit.UIImage.RenderingMode"))]
#[derive(Clone, Copy, PartialEq, Eq, Hash, Debug)]
pub enum UiImageRenderingMode {
    #[cfg_attr(rydshift, rydshift_tool::apple(case = "automatic"))]
    Automatic,
    #[cfg_attr(rydshift, rydshift_tool::apple(case = "alwaysOriginal"))]
    AlwaysOriginal,
    #[cfg_attr(rydshift, rydshift_tool::apple(case = "alwaysTemplate"))]
    AlwaysTemplate,
}

/// `UIKit.UIImage.ResizingMode`.
#[cfg_attr(rydshift, rydshift_tool::apple(cases = "UIKit.UIImage.ResizingMode"))]
#[derive(Clone, Copy, PartialEq, Eq, Hash, Debug)]
pub enum UiImageResizingMode {
    #[cfg_attr(rydshift, rydshift_tool::apple(case = "tile"))]
    Tile,
    #[cfg_attr(rydshift, rydshift_tool::apple(case = "stretch"))]
    Stretch,
}
