// UIKit, the interface of iOS and Mac Catalyst.
//
// Written by `tooling/apple/` from the symbol graphs of Xcode build 17F42's SDKs:
// `pixi run generate:apple` writes it again; never edit it.

impl UiImagePickerController {
    /// Sets `UIKit.UIImagePickerController.cameraViewTransform`.
    #[cfg_attr(rydshift, rydshift_tool::apple(property = "cameraViewTransform", set))]
    pub fn set_camera_view_transform(&self, value: CgAffineTransform) {
        let _ = value;
        match self.absent {}
    }

    /// `UIKit.UIImagePickerController.takePicture()`.
    #[cfg_attr(rydshift, rydshift_tool::apple(method = "takePicture()"))]
    pub fn take_picture(&self) {
        match self.absent {}
    }

    /// `UIKit.UIImagePickerController.startVideoCapture()`.
    #[cfg_attr(rydshift, rydshift_tool::apple(method = "startVideoCapture()"))]
    pub fn start_video_capture(&self) -> bool {
        match self.absent {}
    }

    /// `UIKit.UIImagePickerController.stopVideoCapture()`.
    #[cfg_attr(rydshift, rydshift_tool::apple(method = "stopVideoCapture()"))]
    pub fn stop_video_capture(&self) {
        match self.absent {}
    }

    /// `UIKit.UIImagePickerController.cameraCaptureMode`.
    #[cfg_attr(rydshift, rydshift_tool::apple(property = "cameraCaptureMode"))]
    pub fn camera_capture_mode(&self) -> UiImagePickerControllerCameraCaptureMode {
        match self.absent {}
    }

    /// Sets `UIKit.UIImagePickerController.cameraCaptureMode`.
    #[cfg_attr(rydshift, rydshift_tool::apple(property = "cameraCaptureMode", set))]
    pub fn set_camera_capture_mode(&self, value: UiImagePickerControllerCameraCaptureMode) {
        let _ = value;
        match self.absent {}
    }

    /// `UIKit.UIImagePickerController.cameraDevice`.
    #[cfg_attr(rydshift, rydshift_tool::apple(property = "cameraDevice"))]
    pub fn camera_device(&self) -> UiImagePickerControllerCameraDevice {
        match self.absent {}
    }

    /// Sets `UIKit.UIImagePickerController.cameraDevice`.
    #[cfg_attr(rydshift, rydshift_tool::apple(property = "cameraDevice", set))]
    pub fn set_camera_device(&self, value: UiImagePickerControllerCameraDevice) {
        let _ = value;
        match self.absent {}
    }

    /// `UIKit.UIImagePickerController.cameraFlashMode`.
    #[cfg_attr(rydshift, rydshift_tool::apple(property = "cameraFlashMode"))]
    pub fn camera_flash_mode(&self) -> UiImagePickerControllerCameraFlashMode {
        match self.absent {}
    }

    /// Sets `UIKit.UIImagePickerController.cameraFlashMode`.
    #[cfg_attr(rydshift, rydshift_tool::apple(property = "cameraFlashMode", set))]
    pub fn set_camera_flash_mode(&self, value: UiImagePickerControllerCameraFlashMode) {
        let _ = value;
        match self.absent {}
    }
}

impl UiImagePickerController {
    /// `UIKit.UIImagePickerController.init(rootViewController:)`.
    #[cfg_attr(rydshift, rydshift_tool::apple(init = "init(rootViewController:)"))]
    pub fn with_root_view_controller(
        main: MainThread,
        root_view_controller: &UiViewController,
    ) -> UiImagePickerController {
        let _ = root_view_controller;
        main.never()
    }

    /// `UIKit.UIImagePickerController.init(nibName:bundle:)`.
    #[cfg_attr(rydshift, rydshift_tool::apple(init = "init(nibName:bundle:)"))]
    pub fn with_nib_name_bundle(
        main: MainThread,
        nib_name_or_nil: Option<&str>,
        nib_bundle_or_nil: Option<&Bundle>,
    ) -> UiImagePickerController {
        let _ = (nib_name_or_nil, nib_bundle_or_nil);
        main.never()
    }

    /// `UIKit.UIImagePickerController.init(coder:)`.
    #[cfg_attr(rydshift, rydshift_tool::apple(init = "init(coder:)"))]
    pub fn with_coder(main: MainThread, a_decoder: &NsCoder) -> Option<UiImagePickerController> {
        let _ = a_decoder;
        main.never()
    }

    /// `UIKit.UIImagePickerController.init()`.
    #[cfg_attr(rydshift, rydshift_tool::apple(init = "init()"))]
    pub fn new(main: MainThread) -> UiImagePickerController {
        main.never()
    }
}

/// `UIKit.UIImagePickerController.CameraCaptureMode`.
#[cfg_attr(
    rydshift,
    rydshift_tool::apple(cases = "UIKit.UIImagePickerController.CameraCaptureMode")
)]
#[derive(Clone, Copy, PartialEq, Eq, Hash, Debug)]
pub enum UiImagePickerControllerCameraCaptureMode {
    #[cfg_attr(rydshift, rydshift_tool::apple(case = "photo"))]
    Photo,
    #[cfg_attr(rydshift, rydshift_tool::apple(case = "video"))]
    Video,
}

/// `UIKit.UIImagePickerController.CameraDevice`.
#[cfg_attr(
    rydshift,
    rydshift_tool::apple(cases = "UIKit.UIImagePickerController.CameraDevice")
)]
#[derive(Clone, Copy, PartialEq, Eq, Hash, Debug)]
pub enum UiImagePickerControllerCameraDevice {
    #[cfg_attr(rydshift, rydshift_tool::apple(case = "rear"))]
    Rear,
    #[cfg_attr(rydshift, rydshift_tool::apple(case = "front"))]
    Front,
}

/// `UIKit.UIImagePickerController.CameraFlashMode`.
#[cfg_attr(
    rydshift,
    rydshift_tool::apple(cases = "UIKit.UIImagePickerController.CameraFlashMode")
)]
#[derive(Clone, Copy, PartialEq, Eq, Hash, Debug)]
pub enum UiImagePickerControllerCameraFlashMode {
    #[cfg_attr(rydshift, rydshift_tool::apple(case = "off"))]
    Off,
    #[cfg_attr(rydshift, rydshift_tool::apple(case = "auto"))]
    Auto,
    #[cfg_attr(rydshift, rydshift_tool::apple(case = "on"))]
    On,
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
