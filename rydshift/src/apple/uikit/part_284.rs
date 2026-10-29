// UIKit, the interface of iOS and Mac Catalyst.
//
// Written by `tooling/apple/` from the symbol graphs of Xcode build 17F42's SDKs:
// `pixi run generate:apple` writes it again; never edit it.

impl UiPasteboard {
    /// `UIKit.UIPasteboard.typeListImage`.
    #[cfg_attr(rydshift, rydshift_tool::apple(static_property = "typeListImage"))]
    pub fn type_list_image(platform: Platform) -> NsArray {
        platform.never()
    }

    /// Sets `UIKit.UIPasteboard.typeListImage`.
    #[cfg_attr(rydshift, rydshift_tool::apple(static_property = "typeListImage", set))]
    pub fn set_type_list_image(platform: Platform, value: &NsArray) {
        let _ = value;
        platform.never()
    }

    /// `UIKit.UIPasteboard.typeListColor`.
    #[cfg_attr(rydshift, rydshift_tool::apple(static_property = "typeListColor"))]
    pub fn type_list_color(platform: Platform) -> NsArray {
        platform.never()
    }

    /// Sets `UIKit.UIPasteboard.typeListColor`.
    #[cfg_attr(rydshift, rydshift_tool::apple(static_property = "typeListColor", set))]
    pub fn set_type_list_color(platform: Platform, value: &NsArray) {
        let _ = value;
        platform.never()
    }

    /// `UIKit.UIPasteboard.typeAutomatic`.
    #[cfg_attr(rydshift, rydshift_tool::apple(static_property = "typeAutomatic"))]
    pub fn type_automatic(platform: Platform) -> String {
        platform.never()
    }

    /// `UIKit.UIPasteboard.init()`.
    #[cfg_attr(rydshift, rydshift_tool::apple(init = "init()"))]
    pub fn new(platform: Platform) -> UiPasteboard {
        platform.never()
    }
}

/// `UIKit.UIPasteboard.DetectedValues`.
#[cfg_attr(
    rydshift,
    rydshift_tool::apple(structure = "UIKit.UIPasteboard.DetectedValues")
)]
pub struct UiPasteboardDetectedValues {
    pub(crate) absent: Absent,
}

impl Clone for UiPasteboardDetectedValues {
    #[cfg_attr(rydshift, rydshift_tool::apple(identity))]
    fn clone(&self) -> Self {
        match self.absent {}
    }
}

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
