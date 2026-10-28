// UIKit, the interface of iOS and Mac Catalyst.
//
// Written by `tooling/apple/` from the symbol graphs of Xcode build 17F42's SDKs:
// `pixi run generate:apple` writes it again; never edit it.

/// `UIKit.UIImagePickerController.InfoKey`.
#[cfg_attr(
    rydshift,
    rydshift_tool::apple(structure = "UIKit.UIImagePickerController.InfoKey")
)]
pub struct UiImagePickerControllerInfoKey {
    pub(crate) absent: Absent,
}

impl Clone for UiImagePickerControllerInfoKey {
    #[cfg_attr(rydshift, rydshift_tool::apple(identity))]
    fn clone(&self) -> Self {
        match self.absent {}
    }
}

impl UiImagePickerControllerInfoKey {
    /// `UIKit.UIImagePickerController.InfoKey.init(rawValue:)`.
    #[cfg_attr(rydshift, rydshift_tool::apple(init = "init(rawValue:)", main_actor))]
    pub fn with_raw_value(main: MainThread, raw_value: &str) -> UiImagePickerControllerInfoKey {
        let _ = raw_value;
        main.never()
    }

    /// `UIKit.UIImagePickerController.InfoKey.mediaType`.
    #[cfg_attr(
        rydshift,
        rydshift_tool::apple(static_property = "mediaType", main_actor)
    )]
    pub fn media_type(main: MainThread) -> UiImagePickerControllerInfoKey {
        main.never()
    }

    /// `UIKit.UIImagePickerController.InfoKey.originalImage`.
    #[cfg_attr(
        rydshift,
        rydshift_tool::apple(static_property = "originalImage", main_actor)
    )]
    pub fn original_image(main: MainThread) -> UiImagePickerControllerInfoKey {
        main.never()
    }

    /// `UIKit.UIImagePickerController.InfoKey.editedImage`.
    #[cfg_attr(
        rydshift,
        rydshift_tool::apple(static_property = "editedImage", main_actor)
    )]
    pub fn edited_image(main: MainThread) -> UiImagePickerControllerInfoKey {
        main.never()
    }

    /// `UIKit.UIImagePickerController.InfoKey.cropRect`.
    #[cfg_attr(
        rydshift,
        rydshift_tool::apple(static_property = "cropRect", main_actor)
    )]
    pub fn crop_rect(main: MainThread) -> UiImagePickerControllerInfoKey {
        main.never()
    }

    /// `UIKit.UIImagePickerController.InfoKey.mediaURL`.
    #[cfg_attr(
        rydshift,
        rydshift_tool::apple(static_property = "mediaURL", main_actor)
    )]
    pub fn media_url(main: MainThread) -> UiImagePickerControllerInfoKey {
        main.never()
    }

    /// `UIKit.UIImagePickerController.InfoKey.mediaMetadata`.
    #[cfg_attr(
        rydshift,
        rydshift_tool::apple(static_property = "mediaMetadata", main_actor)
    )]
    pub fn media_metadata(main: MainThread) -> UiImagePickerControllerInfoKey {
        main.never()
    }

    /// `UIKit.UIImagePickerController.InfoKey.livePhoto`.
    #[cfg_attr(
        rydshift,
        rydshift_tool::apple(static_property = "livePhoto", main_actor)
    )]
    pub fn live_photo(main: MainThread) -> UiImagePickerControllerInfoKey {
        main.never()
    }

    /// `UIKit.UIImagePickerController.InfoKey.imageURL`.
    #[cfg_attr(
        rydshift,
        rydshift_tool::apple(static_property = "imageURL", main_actor)
    )]
    pub fn image_url(main: MainThread) -> UiImagePickerControllerInfoKey {
        main.never()
    }
}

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
