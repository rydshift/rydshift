// UIKit, the interface of iOS and Mac Catalyst.
//
// Written by `tooling/apple/` from the symbol graphs of Xcode build 17F42's SDKs:
// `pixi run generate:apple` writes it again; never edit it.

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

impl UiDocumentBrowserTransitionController {
    /// `UIKit.UIDocumentBrowserTransitionController.loadingProgress`.
    #[cfg_attr(rydshift, rydshift_tool::apple(property = "loadingProgress"))]
    pub fn loading_progress(&self) -> Option<Progress> {
        match self.absent {}
    }

    /// Sets `UIKit.UIDocumentBrowserTransitionController.loadingProgress`.
    #[cfg_attr(rydshift, rydshift_tool::apple(property = "loadingProgress", set))]
    pub fn set_loading_progress(&self, value: Option<&Progress>) {
        let _ = value;
        match self.absent {}
    }

    /// `UIKit.UIDocumentBrowserTransitionController.targetView`.
    #[cfg_attr(rydshift, rydshift_tool::apple(property = "targetView"))]
    pub fn target_view(&self) -> Option<UiView> {
        match self.absent {}
    }

    /// Sets `UIKit.UIDocumentBrowserTransitionController.targetView`.
    #[cfg_attr(rydshift, rydshift_tool::apple(property = "targetView", set))]
    pub fn set_target_view(&self, value: Option<&UiView>) {
        let _ = value;
        match self.absent {}
    }

    /// `UIKit.UIDocumentBrowserTransitionController.animationEnded(_:)`.
    #[cfg_attr(rydshift, rydshift_tool::apple(method = "animationEnded(_:)"))]
    pub fn animation_ended(&self, transition_completed: bool) {
        let _ = transition_completed;
        match self.absent {}
    }
}

/// `UIKit.UIDocumentBrowserViewController`.
#[cfg_attr(
    rydshift,
    rydshift_tool::apple(class = "UIKit.UIDocumentBrowserViewController", main_actor)
)]
pub struct UiDocumentBrowserViewController {
    pub(crate) absent: Absent,
    /// Keeps the value on the main thread, which made it.
    local: PhantomData<*const ()>,
}

impl Clone for UiDocumentBrowserViewController {
    #[cfg_attr(rydshift, rydshift_tool::apple(identity))]
    fn clone(&self) -> Self {
        let _ = self.local;
        match self.absent {}
    }
}

impl UiDocumentBrowserViewController {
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

    /// The value, where `object` is a `UIKit.UIDocumentBrowserViewController`.
    #[cfg_attr(rydshift, rydshift_tool::apple(downcast))]
    pub fn downcast(object: &NsObject) -> Option<UiDocumentBrowserViewController> {
        let _ = object;
        None
    }

    /// Whether `other` is the same object.
    #[cfg_attr(rydshift, rydshift_tool::apple(identical))]
    pub fn identical(&self, other: &UiDocumentBrowserViewController) -> bool {
        let _ = other;
        match self.absent {}
    }
}
