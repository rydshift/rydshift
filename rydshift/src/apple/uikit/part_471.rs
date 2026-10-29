// UIKit, the interface of iOS and Mac Catalyst.
//
// Written by `tooling/apple/` from the symbol graphs of Xcode build 17F42's SDKs:
// `pixi run generate:apple` writes it again; never edit it.

impl UiVibrancyEffectStyle {
    /// `UIKit.UIVibrancyEffectStyle.label`.
    pub const LABEL: UiVibrancyEffectStyle = UiVibrancyEffectStyle(0);

    /// `UIKit.UIVibrancyEffectStyle.secondaryLabel`.
    pub const SECONDARY_LABEL: UiVibrancyEffectStyle = UiVibrancyEffectStyle(1);

    /// `UIKit.UIVibrancyEffectStyle.tertiaryLabel`.
    pub const TERTIARY_LABEL: UiVibrancyEffectStyle = UiVibrancyEffectStyle(2);

    /// `UIKit.UIVibrancyEffectStyle.quaternaryLabel`.
    pub const QUATERNARY_LABEL: UiVibrancyEffectStyle = UiVibrancyEffectStyle(3);

    /// `UIKit.UIVibrancyEffectStyle.fill`.
    pub const FILL: UiVibrancyEffectStyle = UiVibrancyEffectStyle(4);

    /// `UIKit.UIVibrancyEffectStyle.secondaryFill`.
    pub const SECONDARY_FILL: UiVibrancyEffectStyle = UiVibrancyEffectStyle(5);

    /// `UIKit.UIVibrancyEffectStyle.tertiaryFill`.
    pub const TERTIARY_FILL: UiVibrancyEffectStyle = UiVibrancyEffectStyle(6);

    /// `UIKit.UIVibrancyEffectStyle.separator`.
    pub const SEPARATOR: UiVibrancyEffectStyle = UiVibrancyEffectStyle(7);
}

/// `UIKit.UIVideoEditorController`.
#[cfg_attr(
    rydshift,
    rydshift_tool::apple(class = "UIKit.UIVideoEditorController", main_actor)
)]
pub struct UiVideoEditorController {
    pub(crate) absent: Absent,
    /// Keeps the value on the main thread, which made it.
    local: PhantomData<*const ()>,
}

impl Clone for UiVideoEditorController {
    #[cfg_attr(rydshift, rydshift_tool::apple(identity))]
    fn clone(&self) -> Self {
        let _ = self.local;
        match self.absent {}
    }
}

impl UiVideoEditorController {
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

    /// The value, where `object` is a `UIKit.UIVideoEditorController`.
    #[cfg_attr(rydshift, rydshift_tool::apple(downcast))]
    pub fn downcast(object: &NsObject) -> Option<UiVideoEditorController> {
        let _ = object;
        None
    }

    /// Whether `other` is the same object.
    #[cfg_attr(rydshift, rydshift_tool::apple(identical))]
    pub fn identical(&self, other: &UiVideoEditorController) -> bool {
        let _ = other;
        match self.absent {}
    }
}

impl UiVideoEditorController {
    /// `UIKit.UIVideoEditorController.canEditVideo(atPath:)`.
    #[cfg_attr(
        rydshift,
        rydshift_tool::apple(static_method = "canEditVideo(atPath:)")
    )]
    pub fn can_edit_video(main: MainThread, video_path: &str) -> bool {
        let _ = video_path;
        main.never()
    }

    /// `UIKit.UIVideoEditorController.videoPath`.
    #[cfg_attr(rydshift, rydshift_tool::apple(property = "videoPath"))]
    pub fn video_path(&self) -> String {
        match self.absent {}
    }

    /// Sets `UIKit.UIVideoEditorController.videoPath`.
    #[cfg_attr(rydshift, rydshift_tool::apple(property = "videoPath", set))]
    pub fn set_video_path(&self, value: &str) {
        let _ = value;
        match self.absent {}
    }

    /// `UIKit.UIVideoEditorController.videoMaximumDuration`.
    #[cfg_attr(rydshift, rydshift_tool::apple(property = "videoMaximumDuration"))]
    pub fn video_maximum_duration(&self) -> f64 {
        match self.absent {}
    }

    /// Sets `UIKit.UIVideoEditorController.videoMaximumDuration`.
    #[cfg_attr(rydshift, rydshift_tool::apple(property = "videoMaximumDuration", set))]
    pub fn set_video_maximum_duration(&self, value: f64) {
        let _ = value;
        match self.absent {}
    }

    /// `UIKit.UIVideoEditorController.videoQuality`.
    #[cfg_attr(rydshift, rydshift_tool::apple(property = "videoQuality"))]
    pub fn video_quality(&self) -> UiImagePickerControllerQualityType {
        match self.absent {}
    }

    /// Sets `UIKit.UIVideoEditorController.videoQuality`.
    #[cfg_attr(rydshift, rydshift_tool::apple(property = "videoQuality", set))]
    pub fn set_video_quality(&self, value: UiImagePickerControllerQualityType) {
        let _ = value;
        match self.absent {}
    }

    /// `UIKit.UIVideoEditorController.init(rootViewController:)`.
    #[cfg_attr(rydshift, rydshift_tool::apple(init = "init(rootViewController:)"))]
    pub fn with_root_view_controller(
        main: MainThread,
        root_view_controller: &UiViewController,
    ) -> UiVideoEditorController {
        let _ = root_view_controller;
        main.never()
    }

    /// `UIKit.UIVideoEditorController.init(nibName:bundle:)`.
    #[cfg_attr(rydshift, rydshift_tool::apple(init = "init(nibName:bundle:)"))]
    pub fn with_nib_name_bundle(
        main: MainThread,
        nib_name_or_nil: Option<&str>,
        nib_bundle_or_nil: Option<&Bundle>,
    ) -> UiVideoEditorController {
        let _ = (nib_name_or_nil, nib_bundle_or_nil);
        main.never()
    }

    /// `UIKit.UIVideoEditorController.init(coder:)`.
    #[cfg_attr(rydshift, rydshift_tool::apple(init = "init(coder:)"))]
    pub fn with_coder(main: MainThread, a_decoder: &NsCoder) -> Option<UiVideoEditorController> {
        let _ = a_decoder;
        main.never()
    }
}

impl UiVideoEditorController {
    /// `UIKit.UIVideoEditorController.init()`.
    #[cfg_attr(rydshift, rydshift_tool::apple(init = "init()"))]
    pub fn new(main: MainThread) -> UiVideoEditorController {
        main.never()
    }
}

/// `any UIKit.UIVideoEditorControllerDelegate`.
#[cfg_attr(
    rydshift,
    rydshift_tool::apple(protocol = "UIKit.UIVideoEditorControllerDelegate", main_actor)
)]
pub struct AnyUiVideoEditorControllerDelegate {
    pub(crate) absent: Absent,
    /// Keeps the value on the main thread, which made it.
    local: PhantomData<*const ()>,
}

impl Clone for AnyUiVideoEditorControllerDelegate {
    #[cfg_attr(rydshift, rydshift_tool::apple(identity))]
    fn clone(&self) -> Self {
        let _ = self.local;
        match self.absent {}
    }
}

impl AnyUiVideoEditorControllerDelegate {
    /// Whether `other` is the same object.
    #[cfg_attr(rydshift, rydshift_tool::apple(identical))]
    pub fn identical(&self, other: &AnyUiVideoEditorControllerDelegate) -> bool {
        let _ = other;
        match self.absent {}
    }
}

impl AnyUiVideoEditorControllerDelegate {
    /// An object that conforms to `UIKit.UIVideoEditorControllerDelegate` by `value`'s impl of `UiVideoEditorControllerDelegate`, holding `value` until
    /// the platform and Rust let go of it.
    #[cfg_attr(rydshift, rydshift_tool::apple(adapt))]
    pub fn new<T: UiVideoEditorControllerDelegate>(
        main: MainThread,
        value: T,
    ) -> AnyUiVideoEditorControllerDelegate {
        let _ = value;
        main.never()
    }
}
