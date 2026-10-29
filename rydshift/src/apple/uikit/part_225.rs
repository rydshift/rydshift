// UIKit, the interface of iOS and Mac Catalyst.
//
// Written by `tooling/apple/` from the symbol graphs of Xcode build 17F42's SDKs:
// `pixi run generate:apple` writes it again; never edit it.

impl UiImagePickerControllerCameraFlashMode {
    /// `UIKit.UIImagePickerController.CameraFlashMode.off`.
    pub const OFF: UiImagePickerControllerCameraFlashMode =
        UiImagePickerControllerCameraFlashMode(-1);

    /// `UIKit.UIImagePickerController.CameraFlashMode.auto`.
    pub const AUTO: UiImagePickerControllerCameraFlashMode =
        UiImagePickerControllerCameraFlashMode(0);

    /// `UIKit.UIImagePickerController.CameraFlashMode.on`.
    pub const ON: UiImagePickerControllerCameraFlashMode =
        UiImagePickerControllerCameraFlashMode(1);
}

/// `any UIKit.UIImagePickerControllerDelegate`.
#[cfg_attr(
    rydshift,
    rydshift_tool::apple(protocol = "UIKit.UIImagePickerControllerDelegate", main_actor)
)]
pub struct AnyUiImagePickerControllerDelegate {
    pub(crate) absent: Absent,
    /// Keeps the value on the main thread, which made it.
    local: PhantomData<*const ()>,
}

impl Clone for AnyUiImagePickerControllerDelegate {
    #[cfg_attr(rydshift, rydshift_tool::apple(identity))]
    fn clone(&self) -> Self {
        let _ = self.local;
        match self.absent {}
    }
}

impl AnyUiImagePickerControllerDelegate {
    /// Whether `other` is the same object.
    #[cfg_attr(rydshift, rydshift_tool::apple(identical))]
    pub fn identical(&self, other: &AnyUiImagePickerControllerDelegate) -> bool {
        let _ = other;
        match self.absent {}
    }
}

impl AnyUiImagePickerControllerDelegate {
    /// An object that conforms to `UIKit.UIImagePickerControllerDelegate` by `value`'s impl of `UiImagePickerControllerDelegate`, holding `value` until
    /// the platform and Rust let go of it.
    #[cfg_attr(rydshift, rydshift_tool::apple(adapt))]
    pub fn new<T: UiImagePickerControllerDelegate>(
        main: MainThread,
        value: T,
    ) -> AnyUiImagePickerControllerDelegate {
        let _ = value;
        main.never()
    }
}

/// `UIKit.UIImagePickerControllerDelegate`, which a type conforms to through an adapter: `AnyUiImagePickerControllerDelegate::new`.
#[cfg_attr(
    rydshift,
    rydshift_tool::apple(adapter = "UIKit.UIImagePickerControllerDelegate")
)]
pub trait UiImagePickerControllerDelegate: Sized + 'static {
    /// `UIKit.UIImagePickerControllerDelegate.imagePickerControllerDidCancel(_:)`.
    #[cfg_attr(
        rydshift,
        rydshift_tool::apple(requirement = "imagePickerControllerDidCancel(_:)")
    )]
    fn image_picker_controller_did_cancel(
        &self,
        main: MainThread,
        picker: UiImagePickerController,
    ) {
        let _ = picker;
        main.never()
    }
}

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
    rydshift_tool::apple(raw = "UIKit.UIImagePickerController.QualityType")
)]
#[derive(Clone, Copy, PartialEq, Eq, Hash, Debug)]
pub struct UiImagePickerControllerQualityType(pub isize);

impl UiImagePickerControllerQualityType {
    /// `UIKit.UIImagePickerController.QualityType.typeHigh`.
    pub const TYPE_HIGH: UiImagePickerControllerQualityType = UiImagePickerControllerQualityType(0);

    /// `UIKit.UIImagePickerController.QualityType.typeMedium`.
    pub const TYPE_MEDIUM: UiImagePickerControllerQualityType =
        UiImagePickerControllerQualityType(1);

    /// `UIKit.UIImagePickerController.QualityType.typeLow`.
    pub const TYPE_LOW: UiImagePickerControllerQualityType = UiImagePickerControllerQualityType(2);

    /// `UIKit.UIImagePickerController.QualityType.type640x480`.
    pub const TYPE_640_X_480: UiImagePickerControllerQualityType =
        UiImagePickerControllerQualityType(3);

    /// `UIKit.UIImagePickerController.QualityType.typeIFrame1280x720`.
    pub const TYPE_I_FRAME_1280_X_720: UiImagePickerControllerQualityType =
        UiImagePickerControllerQualityType(4);

    /// `UIKit.UIImagePickerController.QualityType.typeIFrame960x540`.
    pub const TYPE_I_FRAME_960_X_540: UiImagePickerControllerQualityType =
        UiImagePickerControllerQualityType(5);
}

/// `UIKit.UIImagePickerController.SourceType`.
#[cfg_attr(
    rydshift,
    rydshift_tool::apple(raw = "UIKit.UIImagePickerController.SourceType")
)]
#[derive(Clone, Copy, PartialEq, Eq, Hash, Debug)]
pub struct UiImagePickerControllerSourceType(pub isize);

impl UiImagePickerControllerSourceType {
    /// `UIKit.UIImagePickerController.SourceType.camera`.
    pub const CAMERA: UiImagePickerControllerSourceType = UiImagePickerControllerSourceType(1);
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
