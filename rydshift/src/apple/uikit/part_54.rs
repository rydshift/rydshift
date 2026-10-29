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
    rydshift_tool::apple(raw = "UIKit.UIAccessibility.GuidedAccessError.Code")
)]
#[derive(Clone, Copy, PartialEq, Eq, Hash, Debug)]
pub struct UiAccessibilityGuidedAccessErrorCode(pub isize);

impl UiAccessibilityGuidedAccessErrorCode {
    /// `UIKit.UIAccessibility.GuidedAccessError.Code.permissionDenied`.
    pub const PERMISSION_DENIED: UiAccessibilityGuidedAccessErrorCode =
        UiAccessibilityGuidedAccessErrorCode(0);

    /// `UIKit.UIAccessibility.GuidedAccessError.Code.failed`.
    pub const FAILED: UiAccessibilityGuidedAccessErrorCode =
        UiAccessibilityGuidedAccessErrorCode(9223372036854775807);
}

/// `UIKit.UIAccessibility.GuidedAccessRestrictionState`.
#[cfg_attr(
    rydshift,
    rydshift_tool::apple(raw = "UIKit.UIAccessibility.GuidedAccessRestrictionState")
)]
#[derive(Clone, Copy, PartialEq, Eq, Hash, Debug)]
pub struct UiAccessibilityGuidedAccessRestrictionState(pub isize);

impl UiAccessibilityGuidedAccessRestrictionState {
    /// `UIKit.UIAccessibility.GuidedAccessRestrictionState.allow`.
    pub const ALLOW: UiAccessibilityGuidedAccessRestrictionState =
        UiAccessibilityGuidedAccessRestrictionState(0);

    /// `UIKit.UIAccessibility.GuidedAccessRestrictionState.deny`.
    pub const DENY: UiAccessibilityGuidedAccessRestrictionState =
        UiAccessibilityGuidedAccessRestrictionState(1);
}

/// `UIKit.UIAccessibility.HearingDeviceEar`.
#[cfg_attr(
    rydshift,
    rydshift_tool::apple(raw = "UIKit.UIAccessibility.HearingDeviceEar", options)
)]
#[derive(Clone, Copy, PartialEq, Eq, Hash, Debug)]
pub struct UiAccessibilityHearingDeviceEar(pub usize);

impl std::ops::BitOr for UiAccessibilityHearingDeviceEar {
    type Output = UiAccessibilityHearingDeviceEar;

    fn bitor(self, other: UiAccessibilityHearingDeviceEar) -> UiAccessibilityHearingDeviceEar {
        UiAccessibilityHearingDeviceEar(self.0 | other.0)
    }
}

impl UiAccessibilityHearingDeviceEar {
    /// `UIKit.UIAccessibility.HearingDeviceEar.left`.
    pub const LEFT: UiAccessibilityHearingDeviceEar = UiAccessibilityHearingDeviceEar(2);

    /// `UIKit.UIAccessibility.HearingDeviceEar.right`.
    pub const RIGHT: UiAccessibilityHearingDeviceEar = UiAccessibilityHearingDeviceEar(4);

    /// `UIKit.UIAccessibility.HearingDeviceEar.both`.
    pub const BOTH: UiAccessibilityHearingDeviceEar = UiAccessibilityHearingDeviceEar(6);
}

/// `any UIKit.UIAccessibilityIdentification`.
#[cfg_attr(
    rydshift,
    rydshift_tool::apple(protocol = "UIKit.UIAccessibilityIdentification")
)]
pub struct AnyUiAccessibilityIdentification {
    pub(crate) absent: Absent,
}

impl Clone for AnyUiAccessibilityIdentification {
    #[cfg_attr(rydshift, rydshift_tool::apple(identity))]
    fn clone(&self) -> Self {
        match self.absent {}
    }
}

impl AnyUiAccessibilityIdentification {
    /// Whether `other` is the same object.
    #[cfg_attr(rydshift, rydshift_tool::apple(identical))]
    pub fn identical(&self, other: &AnyUiAccessibilityIdentification) -> bool {
        let _ = other;
        match self.absent {}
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
