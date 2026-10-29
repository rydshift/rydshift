// UIKit, the interface of iOS and Mac Catalyst.
//
// Written by `tooling/apple/` from the symbol graphs of Xcode build 17F42's SDKs:
// `pixi run generate:apple` writes it again; never edit it.

impl UiTraitAccessibilityContrast {
    /// `UIKit.UITraitAccessibilityContrast.defaultValue`.
    #[cfg_attr(rydshift, rydshift_tool::apple(static_property = "defaultValue"))]
    pub fn default_value(platform: Platform) -> UiAccessibilityContrast {
        platform.never()
    }

    /// `UIKit.UITraitAccessibilityContrast.name`.
    #[cfg_attr(rydshift, rydshift_tool::apple(static_property = "name"))]
    pub fn name(platform: Platform) -> String {
        platform.never()
    }

    /// `UIKit.UITraitAccessibilityContrast.identifier`.
    #[cfg_attr(rydshift, rydshift_tool::apple(static_property = "identifier"))]
    pub fn identifier(platform: Platform) -> String {
        platform.never()
    }

    /// `UIKit.UITraitAccessibilityContrast.affectsColorAppearance`.
    #[cfg_attr(
        rydshift,
        rydshift_tool::apple(static_property = "affectsColorAppearance")
    )]
    pub fn affects_color_appearance(platform: Platform) -> bool {
        platform.never()
    }
}

/// `UIKit.UITraitActiveAppearance`.
#[cfg_attr(
    rydshift,
    rydshift_tool::apple(structure = "UIKit.UITraitActiveAppearance")
)]
pub struct UiTraitActiveAppearance {
    pub(crate) absent: Absent,
}

impl Clone for UiTraitActiveAppearance {
    #[cfg_attr(rydshift, rydshift_tool::apple(identity))]
    fn clone(&self) -> Self {
        match self.absent {}
    }
}

impl UiTraitActiveAppearance {
    /// `UIKit.UITraitActiveAppearance.defaultValue`.
    #[cfg_attr(rydshift, rydshift_tool::apple(static_property = "defaultValue"))]
    pub fn default_value(platform: Platform) -> UiUserInterfaceActiveAppearance {
        platform.never()
    }

    /// `UIKit.UITraitActiveAppearance.name`.
    #[cfg_attr(rydshift, rydshift_tool::apple(static_property = "name"))]
    pub fn name(platform: Platform) -> String {
        platform.never()
    }

    /// `UIKit.UITraitActiveAppearance.identifier`.
    #[cfg_attr(rydshift, rydshift_tool::apple(static_property = "identifier"))]
    pub fn identifier(platform: Platform) -> String {
        platform.never()
    }

    /// `UIKit.UITraitActiveAppearance.affectsColorAppearance`.
    #[cfg_attr(
        rydshift,
        rydshift_tool::apple(static_property = "affectsColorAppearance")
    )]
    pub fn affects_color_appearance(platform: Platform) -> bool {
        platform.never()
    }
}

/// `any UIKit.UITraitBridgedEnvironmentKey`.
#[cfg_attr(
    rydshift,
    rydshift_tool::apple(protocol = "UIKit.UITraitBridgedEnvironmentKey")
)]
pub struct AnyUiTraitBridgedEnvironmentKey {
    pub(crate) absent: Absent,
}

impl Clone for AnyUiTraitBridgedEnvironmentKey {
    #[cfg_attr(rydshift, rydshift_tool::apple(identity))]
    fn clone(&self) -> Self {
        match self.absent {}
    }
}

impl AnyUiTraitBridgedEnvironmentKey {
    /// Whether `other` is the same object.
    #[cfg_attr(rydshift, rydshift_tool::apple(identical))]
    pub fn identical(&self, other: &AnyUiTraitBridgedEnvironmentKey) -> bool {
        let _ = other;
        match self.absent {}
    }
}

/// `any UIKit.UITraitChangeObservable`.
#[cfg_attr(
    rydshift,
    rydshift_tool::apple(protocol = "UIKit.UITraitChangeObservable", main_actor)
)]
pub struct AnyUiTraitChangeObservable {
    pub(crate) absent: Absent,
    /// Keeps the value on the main thread, which made it.
    local: PhantomData<*const ()>,
}

impl Clone for AnyUiTraitChangeObservable {
    #[cfg_attr(rydshift, rydshift_tool::apple(identity))]
    fn clone(&self) -> Self {
        let _ = self.local;
        match self.absent {}
    }
}

impl AnyUiTraitChangeObservable {
    /// Whether `other` is the same object.
    #[cfg_attr(rydshift, rydshift_tool::apple(identical))]
    pub fn identical(&self, other: &AnyUiTraitChangeObservable) -> bool {
        let _ = other;
        match self.absent {}
    }
}

/// `any UIKit.UITraitChangeRegistration`.
#[cfg_attr(
    rydshift,
    rydshift_tool::apple(protocol = "UIKit.UITraitChangeRegistration", main_actor)
)]
pub struct AnyUiTraitChangeRegistration {
    pub(crate) absent: Absent,
    /// Keeps the value on the main thread, which made it.
    local: PhantomData<*const ()>,
}

impl Clone for AnyUiTraitChangeRegistration {
    #[cfg_attr(rydshift, rydshift_tool::apple(identity))]
    fn clone(&self) -> Self {
        let _ = self.local;
        match self.absent {}
    }
}

impl AnyUiTraitChangeRegistration {
    /// Whether `other` is the same object.
    #[cfg_attr(rydshift, rydshift_tool::apple(identical))]
    pub fn identical(&self, other: &AnyUiTraitChangeRegistration) -> bool {
        let _ = other;
        match self.absent {}
    }
}

/// `UIKit.UITraitCollection`.
#[cfg_attr(rydshift, rydshift_tool::apple(class = "UIKit.UITraitCollection"))]
pub struct UiTraitCollection {
    pub(crate) absent: Absent,
}

impl Clone for UiTraitCollection {
    #[cfg_attr(rydshift, rydshift_tool::apple(identity))]
    fn clone(&self) -> Self {
        match self.absent {}
    }
}

impl UiTraitCollection {
    /// The value as a `ObjectiveC.NSObject`, a class it descends from.
    #[cfg_attr(rydshift, rydshift_tool::apple(upcast))]
    pub fn as_ns_object(&self) -> NsObject {
        match self.absent {}
    }

    /// The value, where `object` is a `UIKit.UITraitCollection`.
    #[cfg_attr(rydshift, rydshift_tool::apple(downcast))]
    pub fn downcast(object: &NsObject) -> Option<UiTraitCollection> {
        let _ = object;
        None
    }

    /// Whether `other` is the same object.
    #[cfg_attr(rydshift, rydshift_tool::apple(identical))]
    pub fn identical(&self, other: &UiTraitCollection) -> bool {
        let _ = other;
        match self.absent {}
    }
}
