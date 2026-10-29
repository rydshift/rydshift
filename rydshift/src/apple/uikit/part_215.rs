// UIKit, the interface of iOS and Mac Catalyst.
//
// Written by `tooling/apple/` from the symbol graphs of Xcode build 17F42's SDKs:
// `pixi run generate:apple` writes it again; never edit it.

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

/// `UIKit.UIImagePickerController`.
#[cfg_attr(
    rydshift,
    rydshift_tool::apple(class = "UIKit.UIImagePickerController", main_actor)
)]
pub struct UiImagePickerController {
    pub(crate) absent: Absent,
    /// Keeps the value on the main thread, which made it.
    local: PhantomData<*const ()>,
}

impl Clone for UiImagePickerController {
    #[cfg_attr(rydshift, rydshift_tool::apple(identity))]
    fn clone(&self) -> Self {
        let _ = self.local;
        match self.absent {}
    }
}

impl UiImagePickerController {
    /// The value as a `UIKit.UINavigationController`, a class it descends from.
    #[cfg_attr(rydshift, rydshift_tool::apple(upcast))]
    pub fn as_ui_navigation_controller(&self) -> UiNavigationController {
        match self.absent {}
    }

    /// The value as a `UIKit.UIViewController`, a class it descends from.
    #[cfg_attr(rydshift, rydshift_tool::apple(upcast))]
    pub fn as_ui_view_controller(&self) -> UiViewController {
        match self.absent {}
    }

    /// The value as a `UIKit.UIResponder`, a class it descends from.
    #[cfg_attr(rydshift, rydshift_tool::apple(upcast))]
    pub fn as_ui_responder(&self) -> UiResponder {
        match self.absent {}
    }

    /// The value as a `ObjectiveC.NSObject`, a class it descends from.
    #[cfg_attr(rydshift, rydshift_tool::apple(upcast))]
    pub fn as_ns_object(&self) -> NsObject {
        match self.absent {}
    }

    /// The value, where `object` is a `UIKit.UIImagePickerController`.
    #[cfg_attr(rydshift, rydshift_tool::apple(downcast))]
    pub fn downcast(object: &NsObject) -> Option<UiImagePickerController> {
        let _ = object;
        None
    }

    /// Whether `other` is the same object.
    #[cfg_attr(rydshift, rydshift_tool::apple(identical))]
    pub fn identical(&self, other: &UiImagePickerController) -> bool {
        let _ = other;
        match self.absent {}
    }
}

impl UiImagePickerController {
    /// `UIKit.UIImagePickerController.isSourceTypeAvailable(_:)`.
    #[cfg_attr(
        rydshift,
        rydshift_tool::apple(static_method = "isSourceTypeAvailable(_:)")
    )]
    pub fn is_source_type_available(
        main: MainThread,
        source_type: UiImagePickerControllerSourceType,
    ) -> bool {
        let _ = source_type;
        main.never()
    }

    /// `UIKit.UIImagePickerController.availableMediaTypes(for:)`.
    #[cfg_attr(
        rydshift,
        rydshift_tool::apple(static_method = "availableMediaTypes(for:)")
    )]
    pub fn available_media_types(
        main: MainThread,
        source_type: UiImagePickerControllerSourceType,
    ) -> Option<Vec<String>> {
        let _ = source_type;
        main.never()
    }

    /// `UIKit.UIImagePickerController.isCameraDeviceAvailable(_:)`.
    #[cfg_attr(
        rydshift,
        rydshift_tool::apple(static_method = "isCameraDeviceAvailable(_:)")
    )]
    pub fn is_camera_device_available(
        main: MainThread,
        camera_device: UiImagePickerControllerCameraDevice,
    ) -> bool {
        let _ = camera_device;
        main.never()
    }

    /// `UIKit.UIImagePickerController.isFlashAvailable(for:)`.
    #[cfg_attr(
        rydshift,
        rydshift_tool::apple(static_method = "isFlashAvailable(for:)")
    )]
    pub fn is_flash_available(
        main: MainThread,
        camera_device: UiImagePickerControllerCameraDevice,
    ) -> bool {
        let _ = camera_device;
        main.never()
    }

    /// `UIKit.UIImagePickerController.availableCaptureModes(for:)`.
    #[cfg_attr(
        rydshift,
        rydshift_tool::apple(static_method = "availableCaptureModes(for:)")
    )]
    pub fn available_capture_modes(
        main: MainThread,
        camera_device: UiImagePickerControllerCameraDevice,
    ) -> Option<Vec<NsNumber>> {
        let _ = camera_device;
        main.never()
    }

    /// `UIKit.UIImagePickerController.sourceType`.
    #[cfg_attr(rydshift, rydshift_tool::apple(property = "sourceType"))]
    pub fn source_type(&self) -> UiImagePickerControllerSourceType {
        match self.absent {}
    }

    /// Sets `UIKit.UIImagePickerController.sourceType`.
    #[cfg_attr(rydshift, rydshift_tool::apple(property = "sourceType", set))]
    pub fn set_source_type(&self, value: UiImagePickerControllerSourceType) {
        let _ = value;
        match self.absent {}
    }

    /// `UIKit.UIImagePickerController.mediaTypes`.
    #[cfg_attr(rydshift, rydshift_tool::apple(property = "mediaTypes"))]
    pub fn media_types(&self) -> Vec<String> {
        match self.absent {}
    }

    /// Sets `UIKit.UIImagePickerController.mediaTypes`.
    #[cfg_attr(rydshift, rydshift_tool::apple(property = "mediaTypes", set))]
    pub fn set_media_types(&self, value: &[&str]) {
        let _ = value;
        match self.absent {}
    }

    /// `UIKit.UIImagePickerController.allowsEditing`.
    #[cfg_attr(rydshift, rydshift_tool::apple(property = "allowsEditing"))]
    pub fn allows_editing(&self) -> bool {
        match self.absent {}
    }
}
