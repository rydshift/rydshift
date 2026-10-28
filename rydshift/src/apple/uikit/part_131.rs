// UIKit, the interface of iOS and Mac Catalyst.
//
// Written by `tooling/apple/` from the symbol graphs of Xcode build 17F42's SDKs:
// `pixi run generate:apple` writes it again; never edit it.

impl UiDocumentBrowserAction {
    /// `UIKit.UIDocumentBrowserAction.identifier`.
    #[cfg_attr(rydshift, rydshift_tool::apple(property = "identifier"))]
    pub fn identifier(&self) -> String {
        match self.absent {}
    }

    /// `UIKit.UIDocumentBrowserAction.localizedTitle`.
    #[cfg_attr(rydshift, rydshift_tool::apple(property = "localizedTitle"))]
    pub fn localized_title(&self) -> String {
        match self.absent {}
    }

    /// `UIKit.UIDocumentBrowserAction.availability`.
    #[cfg_attr(rydshift, rydshift_tool::apple(property = "availability"))]
    pub fn availability(&self) -> UiDocumentBrowserActionAvailability {
        match self.absent {}
    }

    /// `UIKit.UIDocumentBrowserAction.image`.
    #[cfg_attr(rydshift, rydshift_tool::apple(property = "image"))]
    pub fn image(&self) -> Option<UiImage> {
        match self.absent {}
    }

    /// Sets `UIKit.UIDocumentBrowserAction.image`.
    #[cfg_attr(rydshift, rydshift_tool::apple(property = "image", set))]
    pub fn set_image(&self, value: Option<&UiImage>) {
        let _ = value;
        match self.absent {}
    }

    /// `UIKit.UIDocumentBrowserAction.supportedContentTypes`.
    #[cfg_attr(rydshift, rydshift_tool::apple(property = "supportedContentTypes"))]
    pub fn supported_content_types(&self) -> Vec<String> {
        match self.absent {}
    }

    /// Sets `UIKit.UIDocumentBrowserAction.supportedContentTypes`.
    #[cfg_attr(
        rydshift,
        rydshift_tool::apple(property = "supportedContentTypes", set)
    )]
    pub fn set_supported_content_types(&self, value: &[&str]) {
        let _ = value;
        match self.absent {}
    }

    /// `UIKit.UIDocumentBrowserAction.supportsMultipleItems`.
    #[cfg_attr(rydshift, rydshift_tool::apple(property = "supportsMultipleItems"))]
    pub fn supports_multiple_items(&self) -> bool {
        match self.absent {}
    }

    /// Sets `UIKit.UIDocumentBrowserAction.supportsMultipleItems`.
    #[cfg_attr(
        rydshift,
        rydshift_tool::apple(property = "supportsMultipleItems", set)
    )]
    pub fn set_supports_multiple_items(&self, value: bool) {
        let _ = value;
        match self.absent {}
    }
}

/// `UIKit.UIDocumentBrowserAction.Availability`.
#[cfg_attr(
    rydshift,
    rydshift_tool::apple(structure = "UIKit.UIDocumentBrowserAction.Availability")
)]
pub struct UiDocumentBrowserActionAvailability {
    pub(crate) absent: Absent,
}

impl Clone for UiDocumentBrowserActionAvailability {
    #[cfg_attr(rydshift, rydshift_tool::apple(identity))]
    fn clone(&self) -> Self {
        match self.absent {}
    }
}

impl UiDocumentBrowserActionAvailability {
    /// `UIKit.UIDocumentBrowserAction.Availability.init(rawValue:)`.
    #[cfg_attr(rydshift, rydshift_tool::apple(init = "init(rawValue:)"))]
    pub fn with_raw_value(
        platform: Platform,
        raw_value: isize,
    ) -> UiDocumentBrowserActionAvailability {
        let _ = raw_value;
        platform.never()
    }

    /// `UIKit.UIDocumentBrowserAction.Availability.menu`.
    #[cfg_attr(rydshift, rydshift_tool::apple(static_property = "menu"))]
    pub fn menu(platform: Platform) -> UiDocumentBrowserActionAvailability {
        platform.never()
    }

    /// `UIKit.UIDocumentBrowserAction.Availability.navigationBar`.
    #[cfg_attr(rydshift, rydshift_tool::apple(static_property = "navigationBar"))]
    pub fn navigation_bar(platform: Platform) -> UiDocumentBrowserActionAvailability {
        platform.never()
    }
}

/// `UIKit.UIDocumentBrowserError`.
#[cfg_attr(
    rydshift,
    rydshift_tool::apple(structure = "UIKit.UIDocumentBrowserError")
)]
pub struct UiDocumentBrowserError {
    pub(crate) absent: Absent,
}

impl Clone for UiDocumentBrowserError {
    #[cfg_attr(rydshift, rydshift_tool::apple(identity))]
    fn clone(&self) -> Self {
        match self.absent {}
    }
}

impl UiDocumentBrowserError {
    /// `Foundation.UIDocumentBrowserError.errorCode`.
    #[cfg_attr(rydshift, rydshift_tool::apple(property = "errorCode"))]
    pub fn error_code(&self) -> isize {
        match self.absent {}
    }

    /// `UIKit.UIDocumentBrowserError.errorDomain`.
    #[cfg_attr(rydshift, rydshift_tool::apple(static_property = "errorDomain"))]
    pub fn error_domain(platform: Platform) -> String {
        platform.never()
    }

    /// `UIKit.UIDocumentBrowserError.generic`.
    #[cfg_attr(rydshift, rydshift_tool::apple(static_property = "generic"))]
    pub fn generic(platform: Platform) -> UiDocumentBrowserErrorCode {
        platform.never()
    }

    /// `UIKit.UIDocumentBrowserError.noLocationAvailable`.
    #[cfg_attr(
        rydshift,
        rydshift_tool::apple(static_property = "noLocationAvailable")
    )]
    pub fn no_location_available(platform: Platform) -> UiDocumentBrowserErrorCode {
        platform.never()
    }
}

/// `UIKit.UIDocumentBrowserError.Code`.
#[cfg_attr(
    rydshift,
    rydshift_tool::apple(cases = "UIKit.UIDocumentBrowserError.Code")
)]
#[derive(Clone, Copy, PartialEq, Eq, Hash, Debug)]
pub enum UiDocumentBrowserErrorCode {
    #[cfg_attr(rydshift, rydshift_tool::apple(case = "generic"))]
    Generic,
    #[cfg_attr(rydshift, rydshift_tool::apple(case = "noLocationAvailable"))]
    NoLocationAvailable,
}

/// `UIKit.UIDocumentBrowserTransitionController`.
#[cfg_attr(
    rydshift,
    rydshift_tool::apple(class = "UIKit.UIDocumentBrowserTransitionController", main_actor)
)]
pub struct UiDocumentBrowserTransitionController {
    pub(crate) absent: Absent,
    /// Keeps the value on the main thread, which made it.
    local: PhantomData<*const ()>,
}

impl Clone for UiDocumentBrowserTransitionController {
    #[cfg_attr(rydshift, rydshift_tool::apple(identity))]
    fn clone(&self) -> Self {
        let _ = self.local;
        match self.absent {}
    }
}

impl UiDocumentBrowserTransitionController {
    /// The value as a `ObjectiveC.NSObject`, a class it descends from.
    #[cfg_attr(rydshift, rydshift_tool::apple(upcast))]
    pub fn as_ns_object(&self) -> NsObject {
        match self.absent {}
    }

    /// The value, where `object` is a `UIKit.UIDocumentBrowserTransitionController`.
    #[cfg_attr(rydshift, rydshift_tool::apple(downcast))]
    pub fn downcast(object: &NsObject) -> Option<UiDocumentBrowserTransitionController> {
        let _ = object;
        None
    }

    /// Whether `other` is the same object.
    #[cfg_attr(rydshift, rydshift_tool::apple(identical))]
    pub fn identical(&self, other: &UiDocumentBrowserTransitionController) -> bool {
        let _ = other;
        match self.absent {}
    }
}
