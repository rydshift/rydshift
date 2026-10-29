// UIKit, the interface of iOS and Mac Catalyst.
//
// Written by `tooling/apple/` from the symbol graphs of Xcode build 17F42's SDKs:
// `pixi run generate:apple` writes it again; never edit it.

impl UiImagePickerController {
    /// Sets `UIKit.UIImagePickerController.allowsEditing`.
    #[cfg_attr(rydshift, rydshift_tool::apple(property = "allowsEditing", set))]
    pub fn set_allows_editing(&self, value: bool) {
        let _ = value;
        match self.absent {}
    }

    /// `UIKit.UIImagePickerController.videoMaximumDuration`.
    #[cfg_attr(rydshift, rydshift_tool::apple(property = "videoMaximumDuration"))]
    pub fn video_maximum_duration(&self) -> f64 {
        match self.absent {}
    }

    /// Sets `UIKit.UIImagePickerController.videoMaximumDuration`.
    #[cfg_attr(rydshift, rydshift_tool::apple(property = "videoMaximumDuration", set))]
    pub fn set_video_maximum_duration(&self, value: f64) {
        let _ = value;
        match self.absent {}
    }

    /// `UIKit.UIImagePickerController.videoQuality`.
    #[cfg_attr(rydshift, rydshift_tool::apple(property = "videoQuality"))]
    pub fn video_quality(&self) -> UiImagePickerControllerQualityType {
        match self.absent {}
    }

    /// Sets `UIKit.UIImagePickerController.videoQuality`.
    #[cfg_attr(rydshift, rydshift_tool::apple(property = "videoQuality", set))]
    pub fn set_video_quality(&self, value: UiImagePickerControllerQualityType) {
        let _ = value;
        match self.absent {}
    }

    /// `UIKit.UIImagePickerController.showsCameraControls`.
    #[cfg_attr(rydshift, rydshift_tool::apple(property = "showsCameraControls"))]
    pub fn shows_camera_controls(&self) -> bool {
        match self.absent {}
    }

    /// Sets `UIKit.UIImagePickerController.showsCameraControls`.
    #[cfg_attr(rydshift, rydshift_tool::apple(property = "showsCameraControls", set))]
    pub fn set_shows_camera_controls(&self, value: bool) {
        let _ = value;
        match self.absent {}
    }

    /// `UIKit.UIImagePickerController.cameraOverlayView`.
    #[cfg_attr(rydshift, rydshift_tool::apple(property = "cameraOverlayView"))]
    pub fn camera_overlay_view(&self) -> Option<UiView> {
        match self.absent {}
    }

    /// Sets `UIKit.UIImagePickerController.cameraOverlayView`.
    #[cfg_attr(rydshift, rydshift_tool::apple(property = "cameraOverlayView", set))]
    pub fn set_camera_overlay_view(&self, value: Option<&UiView>) {
        let _ = value;
        match self.absent {}
    }

    /// `UIKit.UIImagePickerController.cameraViewTransform`.
    #[cfg_attr(rydshift, rydshift_tool::apple(property = "cameraViewTransform"))]
    pub fn camera_view_transform(&self) -> CgAffineTransform {
        match self.absent {}
    }
}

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
