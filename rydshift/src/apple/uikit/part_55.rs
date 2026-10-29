// UIKit, the interface of iOS and Mac Catalyst.
//
// Written by `tooling/apple/` from the symbol graphs of Xcode build 17F42's SDKs:
// `pixi run generate:apple` writes it again; never edit it.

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

    /// `UIKit.UIAccessibilityLocationDescriptor.init()`.
    #[cfg_attr(rydshift, rydshift_tool::apple(init = "init()"))]
    pub fn new(main: MainThread) -> UiAccessibilityLocationDescriptor {
        main.never()
    }
}

/// `UIKit.UIAccessibilityNavigationStyle`.
#[cfg_attr(
    rydshift,
    rydshift_tool::apple(raw = "UIKit.UIAccessibilityNavigationStyle")
)]
#[derive(Clone, Copy, PartialEq, Eq, Hash, Debug)]
pub struct UiAccessibilityNavigationStyle(pub isize);

impl UiAccessibilityNavigationStyle {
    /// `UIKit.UIAccessibilityNavigationStyle.automatic`.
    pub const AUTOMATIC: UiAccessibilityNavigationStyle = UiAccessibilityNavigationStyle(0);

    /// `UIKit.UIAccessibilityNavigationStyle.separate`.
    pub const SEPARATE: UiAccessibilityNavigationStyle = UiAccessibilityNavigationStyle(1);

    /// `UIKit.UIAccessibilityNavigationStyle.combined`.
    pub const COMBINED: UiAccessibilityNavigationStyle = UiAccessibilityNavigationStyle(2);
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
