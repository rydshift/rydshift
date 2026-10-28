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
    rydshift_tool::apple(raw = "UIKit.UIImagePickerController.CameraCaptureMode")
)]
#[derive(Clone, Copy, PartialEq, Eq, Hash, Debug)]
pub struct UiImagePickerControllerCameraCaptureMode(pub isize);

impl UiImagePickerControllerCameraCaptureMode {
    /// `UIKit.UIImagePickerController.CameraCaptureMode.photo`.
    pub const PHOTO: UiImagePickerControllerCameraCaptureMode =
        UiImagePickerControllerCameraCaptureMode(0);

    /// `UIKit.UIImagePickerController.CameraCaptureMode.video`.
    pub const VIDEO: UiImagePickerControllerCameraCaptureMode =
        UiImagePickerControllerCameraCaptureMode(1);
}

/// `UIKit.UIImagePickerController.CameraDevice`.
#[cfg_attr(
    rydshift,
    rydshift_tool::apple(raw = "UIKit.UIImagePickerController.CameraDevice")
)]
#[derive(Clone, Copy, PartialEq, Eq, Hash, Debug)]
pub struct UiImagePickerControllerCameraDevice(pub isize);

impl UiImagePickerControllerCameraDevice {
    /// `UIKit.UIImagePickerController.CameraDevice.rear`.
    pub const REAR: UiImagePickerControllerCameraDevice = UiImagePickerControllerCameraDevice(0);

    /// `UIKit.UIImagePickerController.CameraDevice.front`.
    pub const FRONT: UiImagePickerControllerCameraDevice = UiImagePickerControllerCameraDevice(1);
}

/// `UIKit.UIImagePickerController.CameraFlashMode`.
#[cfg_attr(
    rydshift,
    rydshift_tool::apple(raw = "UIKit.UIImagePickerController.CameraFlashMode")
)]
#[derive(Clone, Copy, PartialEq, Eq, Hash, Debug)]
pub struct UiImagePickerControllerCameraFlashMode(pub isize);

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
    optional_requirement!("imagePickerControllerDidCancel(_:)" fn image_picker_controller_did_cancel(&self, main: MainThread, picker: UiImagePickerController));
}
