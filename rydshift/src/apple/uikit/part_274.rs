// UIKit, the interface of iOS and Mac Catalyst.
//
// Written by `tooling/apple/` from the symbol graphs of Xcode build 17F42's SDKs:
// `pixi run generate:apple` writes it again; never edit it.

impl UiPasteboardDetectedValues {
    /// `UIKit.UIPasteboard.DetectedValues.probableWebURL`.
    #[cfg_attr(rydshift, rydshift_tool::apple(property = "probableWebURL"))]
    pub fn probable_web_url(&self) -> String {
        match self.absent {}
    }

    /// `UIKit.UIPasteboard.DetectedValues.probableWebSearch`.
    #[cfg_attr(rydshift, rydshift_tool::apple(property = "probableWebSearch"))]
    pub fn probable_web_search(&self) -> String {
        match self.absent {}
    }

    /// `UIKit.UIPasteboard.DetectedValues.number`.
    #[cfg_attr(rydshift, rydshift_tool::apple(property = "number"))]
    pub fn number(&self) -> Option<f64> {
        match self.absent {}
    }
}

/// `UIKit.UIPasteboard.DetectionPattern`.
#[cfg_attr(
    rydshift,
    rydshift_tool::apple(structure = "UIKit.UIPasteboard.DetectionPattern")
)]
pub struct UiPasteboardDetectionPattern {
    pub(crate) absent: Absent,
}

impl Clone for UiPasteboardDetectionPattern {
    #[cfg_attr(rydshift, rydshift_tool::apple(identity))]
    fn clone(&self) -> Self {
        match self.absent {}
    }
}

impl UiPasteboardDetectionPattern {
    /// `UIKit.UIPasteboard.DetectionPattern.init(rawValue:)`.
    #[cfg_attr(rydshift, rydshift_tool::apple(init = "init(rawValue:)"))]
    pub fn with_raw_value(platform: Platform, raw_value: &str) -> UiPasteboardDetectionPattern {
        let _ = raw_value;
        platform.never()
    }

    /// `UIKit.UIPasteboard.DetectionPattern.probableWebURL`.
    #[cfg_attr(rydshift, rydshift_tool::apple(static_property = "probableWebURL"))]
    pub fn probable_web_url(platform: Platform) -> UiPasteboardDetectionPattern {
        platform.never()
    }

    /// `UIKit.UIPasteboard.DetectionPattern.probableWebSearch`.
    #[cfg_attr(rydshift, rydshift_tool::apple(static_property = "probableWebSearch"))]
    pub fn probable_web_search(platform: Platform) -> UiPasteboardDetectionPattern {
        platform.never()
    }

    /// `UIKit.UIPasteboard.DetectionPattern.number`.
    #[cfg_attr(rydshift, rydshift_tool::apple(static_property = "number"))]
    pub fn number(platform: Platform) -> UiPasteboardDetectionPattern {
        platform.never()
    }
}

/// `UIKit.UIPasteboard.Name`.
#[cfg_attr(rydshift, rydshift_tool::apple(structure = "UIKit.UIPasteboard.Name"))]
pub struct UiPasteboardName {
    pub(crate) absent: Absent,
}

impl Clone for UiPasteboardName {
    #[cfg_attr(rydshift, rydshift_tool::apple(identity))]
    fn clone(&self) -> Self {
        match self.absent {}
    }
}

impl UiPasteboardName {
    /// `UIKit.UIPasteboard.Name.init(_:)`.
    #[cfg_attr(rydshift, rydshift_tool::apple(init = "init(_:)"))]
    pub fn new(platform: Platform, raw_value: &str) -> UiPasteboardName {
        let _ = raw_value;
        platform.never()
    }

    /// `UIKit.UIPasteboard.Name.init(rawValue:)`.
    #[cfg_attr(rydshift, rydshift_tool::apple(init = "init(rawValue:)"))]
    pub fn with_raw_value(platform: Platform, raw_value: &str) -> UiPasteboardName {
        let _ = raw_value;
        platform.never()
    }

    /// `UIKit.UIPasteboard.Name.general`.
    #[cfg_attr(rydshift, rydshift_tool::apple(static_property = "general"))]
    pub fn general(platform: Platform) -> UiPasteboardName {
        platform.never()
    }
}

/// `UIKit.UIPasteboard.OptionsKey`.
#[cfg_attr(
    rydshift,
    rydshift_tool::apple(structure = "UIKit.UIPasteboard.OptionsKey")
)]
pub struct UiPasteboardOptionsKey {
    pub(crate) absent: Absent,
}

impl Clone for UiPasteboardOptionsKey {
    #[cfg_attr(rydshift, rydshift_tool::apple(identity))]
    fn clone(&self) -> Self {
        match self.absent {}
    }
}

impl UiPasteboardOptionsKey {
    /// `UIKit.UIPasteboard.OptionsKey.init(rawValue:)`.
    #[cfg_attr(rydshift, rydshift_tool::apple(init = "init(rawValue:)"))]
    pub fn with_raw_value(platform: Platform, raw_value: &str) -> UiPasteboardOptionsKey {
        let _ = raw_value;
        platform.never()
    }

    /// `UIKit.UIPasteboard.OptionsKey.expirationDate`.
    #[cfg_attr(rydshift, rydshift_tool::apple(static_property = "expirationDate"))]
    pub fn expiration_date(platform: Platform) -> UiPasteboardOptionsKey {
        platform.never()
    }

    /// `UIKit.UIPasteboard.OptionsKey.localOnly`.
    #[cfg_attr(rydshift, rydshift_tool::apple(static_property = "localOnly"))]
    pub fn local_only(platform: Platform) -> UiPasteboardOptionsKey {
        platform.never()
    }
}

/// `UIKit.UIPencilHoverPose`.
#[cfg_attr(
    rydshift,
    rydshift_tool::apple(class = "UIKit.UIPencilHoverPose", main_actor)
)]
pub struct UiPencilHoverPose {
    pub(crate) absent: Absent,
    /// Keeps the value on the main thread, which made it.
    local: PhantomData<*const ()>,
}

impl Clone for UiPencilHoverPose {
    #[cfg_attr(rydshift, rydshift_tool::apple(identity))]
    fn clone(&self) -> Self {
        let _ = self.local;
        match self.absent {}
    }
}

impl UiPencilHoverPose {
    /// The value as a `ObjectiveC.NSObject`, a class it descends from.
    #[cfg_attr(rydshift, rydshift_tool::apple(upcast))]
    pub fn as_ns_object(&self) -> NsObject {
        match self.absent {}
    }

    /// The value, where `object` is a `UIKit.UIPencilHoverPose`.
    #[cfg_attr(rydshift, rydshift_tool::apple(downcast))]
    pub fn downcast(object: &NsObject) -> Option<UiPencilHoverPose> {
        let _ = object;
        None
    }

    /// Whether `other` is the same object.
    #[cfg_attr(rydshift, rydshift_tool::apple(identical))]
    pub fn identical(&self, other: &UiPencilHoverPose) -> bool {
        let _ = other;
        match self.absent {}
    }
}

impl UiPencilHoverPose {
    /// `UIKit.UIPencilHoverPose.location`.
    #[cfg_attr(rydshift, rydshift_tool::apple(property = "location"))]
    pub fn location(&self) -> CgPoint {
        match self.absent {}
    }

    /// `UIKit.UIPencilHoverPose.zOffset`.
    #[cfg_attr(rydshift, rydshift_tool::apple(property = "zOffset"))]
    pub fn z_offset(&self) -> f64 {
        match self.absent {}
    }

    /// `UIKit.UIPencilHoverPose.azimuthAngle`.
    #[cfg_attr(rydshift, rydshift_tool::apple(property = "azimuthAngle"))]
    pub fn azimuth_angle(&self) -> f64 {
        match self.absent {}
    }

    /// `UIKit.UIPencilHoverPose.azimuthUnitVector`.
    #[cfg_attr(rydshift, rydshift_tool::apple(property = "azimuthUnitVector"))]
    pub fn azimuth_unit_vector(&self) -> CgVector {
        match self.absent {}
    }

    /// `UIKit.UIPencilHoverPose.altitudeAngle`.
    #[cfg_attr(rydshift, rydshift_tool::apple(property = "altitudeAngle"))]
    pub fn altitude_angle(&self) -> f64 {
        match self.absent {}
    }

    /// `UIKit.UIPencilHoverPose.rollAngle`.
    #[cfg_attr(rydshift, rydshift_tool::apple(property = "rollAngle"))]
    pub fn roll_angle(&self) -> f64 {
        match self.absent {}
    }
}
