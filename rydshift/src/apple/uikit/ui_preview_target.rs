// UIKit, the interface of iOS and Mac Catalyst.
//
// Written by `tooling/apple/` from the symbol graphs of Xcode build 17F42's SDKs:
// `pixi run generate:apple` writes it again; never edit it.

/// `UIKit.UIPreviewTarget`.
#[cfg_attr(
    rydshift,
    rydshift_tool::apple(class = "UIKit.UIPreviewTarget", main_actor)
)]
pub struct UiPreviewTarget {
    pub(crate) absent: Absent,
    /// Keeps the value on the main thread, which made it.
    local: PhantomData<*const ()>,
}

impl Clone for UiPreviewTarget {
    #[cfg_attr(rydshift, rydshift_tool::apple(identity))]
    fn clone(&self) -> Self {
        let _ = self.local;
        match self.absent {}
    }
}

impl UiPreviewTarget {
    /// The value as a `ObjectiveC.NSObject`, a class it descends from.
    #[cfg_attr(rydshift, rydshift_tool::apple(upcast))]
    pub fn as_ns_object(&self) -> NsObject {
        match self.absent {}
    }

    /// The value, where `object` is a `UIKit.UIPreviewTarget`.
    #[cfg_attr(rydshift, rydshift_tool::apple(downcast))]
    pub fn downcast(object: &NsObject) -> Option<UiPreviewTarget> {
        let _ = object;
        None
    }

    /// Whether `other` is the same object.
    #[cfg_attr(rydshift, rydshift_tool::apple(identical))]
    pub fn identical(&self, other: &UiPreviewTarget) -> bool {
        let _ = other;
        match self.absent {}
    }
}

impl UiPreviewTarget {
    /// `UIKit.UIPreviewTarget.init(container:center:transform:)`.
    #[cfg_attr(
        rydshift,
        rydshift_tool::apple(init = "init(container:center:transform:)")
    )]
    pub fn with_container_center_transform(
        main: MainThread,
        container: &UiView,
        center: CgPoint,
        transform: CgAffineTransform,
    ) -> UiPreviewTarget {
        let _ = (container, center, transform);
        main.never()
    }

    /// `UIKit.UIPreviewTarget.init(container:center:)`.
    #[cfg_attr(rydshift, rydshift_tool::apple(init = "init(container:center:)"))]
    pub fn with_container_center(
        main: MainThread,
        container: &UiView,
        center: CgPoint,
    ) -> UiPreviewTarget {
        let _ = (container, center);
        main.never()
    }

    /// `UIKit.UIPreviewTarget.container`.
    #[cfg_attr(rydshift, rydshift_tool::apple(property = "container"))]
    pub fn container(&self) -> UiView {
        match self.absent {}
    }

    /// `UIKit.UIPreviewTarget.center`.
    #[cfg_attr(rydshift, rydshift_tool::apple(property = "center"))]
    pub fn center(&self) -> CgPoint {
        match self.absent {}
    }

    /// `UIKit.UIPreviewTarget.transform`.
    #[cfg_attr(rydshift, rydshift_tool::apple(property = "transform"))]
    pub fn transform(&self) -> CgAffineTransform {
        match self.absent {}
    }

    /// `UIKit.UIPreviewTarget.init()`.
    #[cfg_attr(rydshift, rydshift_tool::apple(init = "init()"))]
    pub fn new(main: MainThread) -> UiPreviewTarget {
        main.never()
    }
}

/// `UIKit.UIPrintError`.
#[cfg_attr(rydshift, rydshift_tool::apple(structure = "UIKit.UIPrintError"))]
pub struct UiPrintError {
    pub(crate) absent: Absent,
}

impl Clone for UiPrintError {
    #[cfg_attr(rydshift, rydshift_tool::apple(identity))]
    fn clone(&self) -> Self {
        match self.absent {}
    }
}

impl UiPrintError {
    /// `Foundation.UIPrintError.errorCode`.
    #[cfg_attr(rydshift, rydshift_tool::apple(property = "errorCode"))]
    pub fn error_code(&self) -> isize {
        match self.absent {}
    }

    /// `UIKit.UIPrintError.errorDomain`.
    #[cfg_attr(rydshift, rydshift_tool::apple(static_property = "errorDomain"))]
    pub fn error_domain(platform: Platform) -> String {
        platform.never()
    }

    /// `UIKit.UIPrintError.notAvailable`.
    #[cfg_attr(rydshift, rydshift_tool::apple(static_property = "notAvailable"))]
    pub fn not_available(platform: Platform) -> UiPrintErrorCode {
        platform.never()
    }

    /// `UIKit.UIPrintError.noContent`.
    #[cfg_attr(rydshift, rydshift_tool::apple(static_property = "noContent"))]
    pub fn no_content(platform: Platform) -> UiPrintErrorCode {
        platform.never()
    }

    /// `UIKit.UIPrintError.unknownImageFormat`.
    #[cfg_attr(rydshift, rydshift_tool::apple(static_property = "unknownImageFormat"))]
    pub fn unknown_image_format(platform: Platform) -> UiPrintErrorCode {
        platform.never()
    }

    /// `UIKit.UIPrintError.jobFailed`.
    #[cfg_attr(rydshift, rydshift_tool::apple(static_property = "jobFailed"))]
    pub fn job_failed(platform: Platform) -> UiPrintErrorCode {
        platform.never()
    }
}

/// `UIKit.UIPrintError.Code`.
#[cfg_attr(rydshift, rydshift_tool::apple(raw = "UIKit.UIPrintError.Code"))]
#[derive(Clone, Copy, PartialEq, Eq, Hash, Debug)]
pub struct UiPrintErrorCode(pub isize);

impl UiPrintErrorCode {
    /// `UIKit.UIPrintError.Code.notAvailable`.
    pub const NOT_AVAILABLE: UiPrintErrorCode = UiPrintErrorCode(1);

    /// `UIKit.UIPrintError.Code.noContent`.
    pub const NO_CONTENT: UiPrintErrorCode = UiPrintErrorCode(2);

    /// `UIKit.UIPrintError.Code.unknownImageFormat`.
    pub const UNKNOWN_IMAGE_FORMAT: UiPrintErrorCode = UiPrintErrorCode(3);

    /// `UIKit.UIPrintError.Code.jobFailed`.
    pub const JOB_FAILED: UiPrintErrorCode = UiPrintErrorCode(4);
}

/// `UIKit.UIPrintFormatter`.
#[cfg_attr(rydshift, rydshift_tool::apple(class = "UIKit.UIPrintFormatter"))]
pub struct UiPrintFormatter {
    pub(crate) absent: Absent,
}

impl Clone for UiPrintFormatter {
    #[cfg_attr(rydshift, rydshift_tool::apple(identity))]
    fn clone(&self) -> Self {
        match self.absent {}
    }
}

impl UiPrintFormatter {
    /// The value as a `ObjectiveC.NSObject`, a class it descends from.
    #[cfg_attr(rydshift, rydshift_tool::apple(upcast))]
    pub fn as_ns_object(&self) -> NsObject {
        match self.absent {}
    }

    /// The value, where `object` is a `UIKit.UIPrintFormatter`.
    #[cfg_attr(rydshift, rydshift_tool::apple(downcast))]
    pub fn downcast(object: &NsObject) -> Option<UiPrintFormatter> {
        let _ = object;
        None
    }

    /// Whether `other` is the same object.
    #[cfg_attr(rydshift, rydshift_tool::apple(identical))]
    pub fn identical(&self, other: &UiPrintFormatter) -> bool {
        let _ = other;
        match self.absent {}
    }
}
