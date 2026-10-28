// UIKit, the interface of iOS and Mac Catalyst.
//
// Written by `tooling/apple/` from the symbol graphs of Xcode build 17F42's SDKs:
// `pixi run generate:apple` writes it again; never edit it.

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

/// `UIKit.UIAccessibility.GuidedAccessError.Code`.
#[cfg_attr(
    rydshift,
    rydshift_tool::apple(cases = "UIKit.UIAccessibility.GuidedAccessError.Code")
)]
#[derive(Clone, Copy, PartialEq, Eq, Hash, Debug)]
pub enum UiAccessibilityGuidedAccessErrorCode {
    #[cfg_attr(rydshift, rydshift_tool::apple(case = "permissionDenied"))]
    PermissionDenied,
    #[cfg_attr(rydshift, rydshift_tool::apple(case = "failed"))]
    Failed,
}

/// `UIKit.UIAccessibility.GuidedAccessRestrictionState`.
#[cfg_attr(
    rydshift,
    rydshift_tool::apple(cases = "UIKit.UIAccessibility.GuidedAccessRestrictionState")
)]
#[derive(Clone, Copy, PartialEq, Eq, Hash, Debug)]
pub enum UiAccessibilityGuidedAccessRestrictionState {
    #[cfg_attr(rydshift, rydshift_tool::apple(case = "allow"))]
    Allow,
    #[cfg_attr(rydshift, rydshift_tool::apple(case = "deny"))]
    Deny,
}

/// `UIKit.UIAccessibility.HearingDeviceEar`.
#[cfg_attr(
    rydshift,
    rydshift_tool::apple(structure = "UIKit.UIAccessibility.HearingDeviceEar")
)]
pub struct UiAccessibilityHearingDeviceEar {
    pub(crate) absent: Absent,
}

impl Clone for UiAccessibilityHearingDeviceEar {
    #[cfg_attr(rydshift, rydshift_tool::apple(identity))]
    fn clone(&self) -> Self {
        match self.absent {}
    }
}

impl UiAccessibilityHearingDeviceEar {
    /// `UIKit.UIAccessibility.HearingDeviceEar.left`.
    #[cfg_attr(rydshift, rydshift_tool::apple(static_property = "left"))]
    pub fn left(platform: Platform) -> UiAccessibilityHearingDeviceEar {
        platform.never()
    }

    /// `UIKit.UIAccessibility.HearingDeviceEar.right`.
    #[cfg_attr(rydshift, rydshift_tool::apple(static_property = "right"))]
    pub fn right(platform: Platform) -> UiAccessibilityHearingDeviceEar {
        platform.never()
    }

    /// `UIKit.UIAccessibility.HearingDeviceEar.both`.
    #[cfg_attr(rydshift, rydshift_tool::apple(static_property = "both"))]
    pub fn both(platform: Platform) -> UiAccessibilityHearingDeviceEar {
        platform.never()
    }
}

/// `UIKit.UIAccessibilityLocationDescriptor`.
#[cfg_attr(
    rydshift,
    rydshift_tool::apple(class = "UIKit.UIAccessibilityLocationDescriptor", main_actor)
)]
pub struct UiAccessibilityLocationDescriptor {
    pub(crate) absent: Absent,
    /// Keeps the value on the main thread, which made it.
    local: PhantomData<*const ()>,
}

impl Clone for UiAccessibilityLocationDescriptor {
    #[cfg_attr(rydshift, rydshift_tool::apple(identity))]
    fn clone(&self) -> Self {
        let _ = self.local;
        match self.absent {}
    }
}

impl UiAccessibilityLocationDescriptor {
    /// The value as a `ObjectiveC.NSObject`, a class it descends from.
    #[cfg_attr(rydshift, rydshift_tool::apple(upcast))]
    pub fn as_ns_object(&self) -> NsObject {
        match self.absent {}
    }

    /// The value, where `object` is a `UIKit.UIAccessibilityLocationDescriptor`.
    #[cfg_attr(rydshift, rydshift_tool::apple(downcast))]
    pub fn downcast(object: &NsObject) -> Option<UiAccessibilityLocationDescriptor> {
        let _ = object;
        None
    }

    /// Whether `other` is the same object.
    #[cfg_attr(rydshift, rydshift_tool::apple(identical))]
    pub fn identical(&self, other: &UiAccessibilityLocationDescriptor) -> bool {
        let _ = other;
        match self.absent {}
    }
}

impl UiAccessibilityLocationDescriptor {
    /// `UIKit.UIAccessibilityLocationDescriptor.init(name:view:)`.
    #[cfg_attr(rydshift, rydshift_tool::apple(init = "init(name:view:)"))]
    pub fn with_name_view(
        main: MainThread,
        name: &str,
        view: &UiView,
    ) -> UiAccessibilityLocationDescriptor {
        let _ = (name, view);
        main.never()
    }

    /// `UIKit.UIAccessibilityLocationDescriptor.init(name:point:in:)`.
    #[cfg_attr(rydshift, rydshift_tool::apple(init = "init(name:point:in:)"))]
    pub fn with_name_point_in(
        main: MainThread,
        name: &str,
        point: CgPoint,
        view: &UiView,
    ) -> UiAccessibilityLocationDescriptor {
        let _ = (name, point, view);
        main.never()
    }

    /// `UIKit.UIAccessibilityLocationDescriptor.init(attributedName:point:in:)`.
    #[cfg_attr(
        rydshift,
        rydshift_tool::apple(init = "init(attributedName:point:in:)")
    )]
    pub fn with_attributed_name_point_in(
        main: MainThread,
        attributed_name: &NsAttributedString,
        point: CgPoint,
        view: &UiView,
    ) -> UiAccessibilityLocationDescriptor {
        let _ = (attributed_name, point, view);
        main.never()
    }

    /// `UIKit.UIAccessibilityLocationDescriptor.view`.
    #[cfg_attr(rydshift, rydshift_tool::apple(property = "view"))]
    pub fn view(&self) -> Option<UiView> {
        match self.absent {}
    }

    /// `UIKit.UIAccessibilityLocationDescriptor.point`.
    #[cfg_attr(rydshift, rydshift_tool::apple(property = "point"))]
    pub fn point(&self) -> CgPoint {
        match self.absent {}
    }

    /// `UIKit.UIAccessibilityLocationDescriptor.name`.
    #[cfg_attr(rydshift, rydshift_tool::apple(property = "name"))]
    pub fn name(&self) -> String {
        match self.absent {}
    }

    /// `UIKit.UIAccessibilityLocationDescriptor.attributedName`.
    #[cfg_attr(rydshift, rydshift_tool::apple(property = "attributedName"))]
    pub fn attributed_name(&self) -> NsAttributedString {
        match self.absent {}
    }
}

/// `UIKit.UIAccessibilityNavigationStyle`.
#[cfg_attr(
    rydshift,
    rydshift_tool::apple(cases = "UIKit.UIAccessibilityNavigationStyle")
)]
#[derive(Clone, Copy, PartialEq, Eq, Hash, Debug)]
pub enum UiAccessibilityNavigationStyle {
    #[cfg_attr(rydshift, rydshift_tool::apple(case = "automatic"))]
    Automatic,
    #[cfg_attr(rydshift, rydshift_tool::apple(case = "separate"))]
    Separate,
    #[cfg_attr(rydshift, rydshift_tool::apple(case = "combined"))]
    Combined,
}

/// `UIKit.UIAccessibility.Notification`.
#[cfg_attr(
    rydshift,
    rydshift_tool::apple(structure = "UIKit.UIAccessibility.Notification")
)]
pub struct UiAccessibilityNotification {
    pub(crate) absent: Absent,
}

impl Clone for UiAccessibilityNotification {
    #[cfg_attr(rydshift, rydshift_tool::apple(identity))]
    fn clone(&self) -> Self {
        match self.absent {}
    }
}
