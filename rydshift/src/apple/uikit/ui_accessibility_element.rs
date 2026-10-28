// UIKit, the interface of iOS and Mac Catalyst.
//
// Written by `tooling/apple/` from the symbol graphs of Xcode build 17F42's SDKs:
// `pixi run generate:apple` writes it again; never edit it.

/// `UIKit.UIAccessibilityElement`.
#[cfg_attr(
    rydshift,
    rydshift_tool::apple(class = "UIKit.UIAccessibilityElement", main_actor)
)]
pub struct UiAccessibilityElement {
    pub(crate) absent: Absent,
    /// Keeps the value on the main thread, which made it.
    local: PhantomData<*const ()>,
}

impl Clone for UiAccessibilityElement {
    #[cfg_attr(rydshift, rydshift_tool::apple(identity))]
    fn clone(&self) -> Self {
        let _ = self.local;
        match self.absent {}
    }
}

impl UiAccessibilityElement {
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

    /// The value, where `object` is a `UIKit.UIAccessibilityElement`.
    #[cfg_attr(rydshift, rydshift_tool::apple(downcast))]
    pub fn downcast(object: &NsObject) -> Option<UiAccessibilityElement> {
        let _ = object;
        None
    }

    /// Whether `other` is the same object.
    #[cfg_attr(rydshift, rydshift_tool::apple(identical))]
    pub fn identical(&self, other: &UiAccessibilityElement) -> bool {
        let _ = other;
        match self.absent {}
    }
}

impl UiAccessibilityElement {
    /// `UIKit.UIAccessibilityElement.init(accessibilityContainer:)`.
    #[cfg_attr(rydshift, rydshift_tool::apple(init = "init(accessibilityContainer:)"))]
    pub fn with_accessibility_container(
        main: MainThread,
        container: &NsObject,
    ) -> UiAccessibilityElement {
        let _ = container;
        main.never()
    }

    /// `UIKit.UIAccessibilityElement.isAccessibilityElement`.
    #[cfg_attr(rydshift, rydshift_tool::apple(property = "isAccessibilityElement"))]
    pub fn is_accessibility_element(&self) -> bool {
        match self.absent {}
    }

    /// Sets `UIKit.UIAccessibilityElement.isAccessibilityElement`.
    #[cfg_attr(
        rydshift,
        rydshift_tool::apple(property = "isAccessibilityElement", set)
    )]
    pub fn set_is_accessibility_element(&self, value: bool) {
        let _ = value;
        match self.absent {}
    }

    /// `UIKit.UIAccessibilityElement.accessibilityLabel`.
    #[cfg_attr(rydshift, rydshift_tool::apple(property = "accessibilityLabel"))]
    pub fn accessibility_label(&self) -> Option<String> {
        match self.absent {}
    }

    /// Sets `UIKit.UIAccessibilityElement.accessibilityLabel`.
    #[cfg_attr(rydshift, rydshift_tool::apple(property = "accessibilityLabel", set))]
    pub fn set_accessibility_label(&self, value: Option<&str>) {
        let _ = value;
        match self.absent {}
    }

    /// `UIKit.UIAccessibilityElement.accessibilityHint`.
    #[cfg_attr(rydshift, rydshift_tool::apple(property = "accessibilityHint"))]
    pub fn accessibility_hint(&self) -> Option<String> {
        match self.absent {}
    }

    /// Sets `UIKit.UIAccessibilityElement.accessibilityHint`.
    #[cfg_attr(rydshift, rydshift_tool::apple(property = "accessibilityHint", set))]
    pub fn set_accessibility_hint(&self, value: Option<&str>) {
        let _ = value;
        match self.absent {}
    }

    /// `UIKit.UIAccessibilityElement.accessibilityValue`.
    #[cfg_attr(rydshift, rydshift_tool::apple(property = "accessibilityValue"))]
    pub fn accessibility_value(&self) -> Option<String> {
        match self.absent {}
    }

    /// Sets `UIKit.UIAccessibilityElement.accessibilityValue`.
    #[cfg_attr(rydshift, rydshift_tool::apple(property = "accessibilityValue", set))]
    pub fn set_accessibility_value(&self, value: Option<&str>) {
        let _ = value;
        match self.absent {}
    }

    /// `UIKit.UIAccessibilityElement.accessibilityFrame`.
    #[cfg_attr(rydshift, rydshift_tool::apple(property = "accessibilityFrame"))]
    pub fn accessibility_frame(&self) -> CgRect {
        match self.absent {}
    }
}

impl UiAccessibilityElement {
    /// Sets `UIKit.UIAccessibilityElement.accessibilityFrame`.
    #[cfg_attr(rydshift, rydshift_tool::apple(property = "accessibilityFrame", set))]
    pub fn set_accessibility_frame(&self, value: CgRect) {
        let _ = value;
        match self.absent {}
    }

    /// `UIKit.UIAccessibilityElement.accessibilityTraits`.
    #[cfg_attr(rydshift, rydshift_tool::apple(property = "accessibilityTraits"))]
    pub fn accessibility_traits(&self) -> UiAccessibilityTraits {
        match self.absent {}
    }

    /// Sets `UIKit.UIAccessibilityElement.accessibilityTraits`.
    #[cfg_attr(rydshift, rydshift_tool::apple(property = "accessibilityTraits", set))]
    pub fn set_accessibility_traits(&self, value: &UiAccessibilityTraits) {
        let _ = value;
        match self.absent {}
    }

    /// `UIKit.UIAccessibilityElement.accessibilityFrameInContainerSpace`.
    #[cfg_attr(
        rydshift,
        rydshift_tool::apple(property = "accessibilityFrameInContainerSpace")
    )]
    pub fn accessibility_frame_in_container_space(&self) -> CgRect {
        match self.absent {}
    }

    /// Sets `UIKit.UIAccessibilityElement.accessibilityFrameInContainerSpace`.
    #[cfg_attr(
        rydshift,
        rydshift_tool::apple(property = "accessibilityFrameInContainerSpace", set)
    )]
    pub fn set_accessibility_frame_in_container_space(&self, value: CgRect) {
        let _ = value;
        match self.absent {}
    }

    /// `UIKit.UIAccessibilityElement.init()`.
    #[cfg_attr(rydshift, rydshift_tool::apple(init = "init()"))]
    pub fn new(main: MainThread) -> UiAccessibilityElement {
        main.never()
    }
}

/// `UIKit.UIAccessibility.ExpandedStatus`.
#[cfg_attr(
    rydshift,
    rydshift_tool::apple(cases = "UIKit.UIAccessibility.ExpandedStatus")
)]
#[derive(Clone, Copy, PartialEq, Eq, Hash, Debug)]
pub enum UiAccessibilityExpandedStatus {
    #[cfg_attr(rydshift, rydshift_tool::apple(case = "unsupported"))]
    Unsupported,
    #[cfg_attr(rydshift, rydshift_tool::apple(case = "expanded"))]
    Expanded,
    #[cfg_attr(rydshift, rydshift_tool::apple(case = "collapsed"))]
    Collapsed,
}

/// `UIKit.UIAccessibility.GuidedAccessError`.
#[cfg_attr(
    rydshift,
    rydshift_tool::apple(structure = "UIKit.UIAccessibility.GuidedAccessError")
)]
pub struct UiAccessibilityGuidedAccessError {
    pub(crate) absent: Absent,
}

impl Clone for UiAccessibilityGuidedAccessError {
    #[cfg_attr(rydshift, rydshift_tool::apple(identity))]
    fn clone(&self) -> Self {
        match self.absent {}
    }
}

impl UiAccessibilityGuidedAccessError {
    /// `Foundation.UIAccessibility.GuidedAccessError.errorCode`.
    #[cfg_attr(rydshift, rydshift_tool::apple(property = "errorCode"))]
    pub fn error_code(&self) -> isize {
        match self.absent {}
    }

    /// `UIKit.UIAccessibility.GuidedAccessError.errorDomain`.
    #[cfg_attr(rydshift, rydshift_tool::apple(static_property = "errorDomain"))]
    pub fn error_domain(platform: Platform) -> String {
        platform.never()
    }

    /// `UIKit.UIAccessibility.GuidedAccessError.permissionDenied`.
    #[cfg_attr(rydshift, rydshift_tool::apple(static_property = "permissionDenied"))]
    pub fn permission_denied(platform: Platform) -> UiAccessibilityGuidedAccessErrorCode {
        platform.never()
    }

    /// `UIKit.UIAccessibility.GuidedAccessError.failed`.
    #[cfg_attr(rydshift, rydshift_tool::apple(static_property = "failed"))]
    pub fn failed(platform: Platform) -> UiAccessibilityGuidedAccessErrorCode {
        platform.never()
    }
}
