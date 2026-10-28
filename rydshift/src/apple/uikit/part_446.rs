// UIKit, the interface of iOS and Mac Catalyst.
//
// Written by `tooling/apple/` from the symbol graphs of Xcode build 17F42's SDKs:
// `pixi run generate:apple` writes it again; never edit it.

impl UiTraitUserInterfaceStyle {
    /// `UIKit.UITraitUserInterfaceStyle.defaultValue`.
    #[cfg_attr(rydshift, rydshift_tool::apple(static_property = "defaultValue"))]
    pub fn default_value(platform: Platform) -> UiUserInterfaceStyle {
        platform.never()
    }

    /// `UIKit.UITraitUserInterfaceStyle.name`.
    #[cfg_attr(rydshift, rydshift_tool::apple(static_property = "name"))]
    pub fn name(platform: Platform) -> String {
        platform.never()
    }

    /// `UIKit.UITraitUserInterfaceStyle.identifier`.
    #[cfg_attr(rydshift, rydshift_tool::apple(static_property = "identifier"))]
    pub fn identifier(platform: Platform) -> String {
        platform.never()
    }

    /// `UIKit.UITraitUserInterfaceStyle.affectsColorAppearance`.
    #[cfg_attr(
        rydshift,
        rydshift_tool::apple(static_property = "affectsColorAppearance")
    )]
    pub fn affects_color_appearance(platform: Platform) -> bool {
        platform.never()
    }
}

/// `UIKit.UITraitVerticalSizeClass`.
#[cfg_attr(
    rydshift,
    rydshift_tool::apple(structure = "UIKit.UITraitVerticalSizeClass")
)]
pub struct UiTraitVerticalSizeClass {
    pub(crate) absent: Absent,
}

impl Clone for UiTraitVerticalSizeClass {
    #[cfg_attr(rydshift, rydshift_tool::apple(identity))]
    fn clone(&self) -> Self {
        match self.absent {}
    }
}

impl UiTraitVerticalSizeClass {
    /// `UIKit.UITraitVerticalSizeClass.defaultValue`.
    #[cfg_attr(rydshift, rydshift_tool::apple(static_property = "defaultValue"))]
    pub fn default_value(platform: Platform) -> UiUserInterfaceSizeClass {
        platform.never()
    }

    /// `UIKit.UITraitVerticalSizeClass.name`.
    #[cfg_attr(rydshift, rydshift_tool::apple(static_property = "name"))]
    pub fn name(platform: Platform) -> String {
        platform.never()
    }

    /// `UIKit.UITraitVerticalSizeClass.identifier`.
    #[cfg_attr(rydshift, rydshift_tool::apple(static_property = "identifier"))]
    pub fn identifier(platform: Platform) -> String {
        platform.never()
    }

    /// `UIKit.UITraitVerticalSizeClass.affectsColorAppearance`.
    #[cfg_attr(
        rydshift,
        rydshift_tool::apple(static_property = "affectsColorAppearance")
    )]
    pub fn affects_color_appearance(platform: Platform) -> bool {
        platform.never()
    }
}

/// `UIKit.UITransitionContextViewControllerKey`.
#[cfg_attr(
    rydshift,
    rydshift_tool::apple(structure = "UIKit.UITransitionContextViewControllerKey")
)]
pub struct UiTransitionContextViewControllerKey {
    pub(crate) absent: Absent,
}

impl Clone for UiTransitionContextViewControllerKey {
    #[cfg_attr(rydshift, rydshift_tool::apple(identity))]
    fn clone(&self) -> Self {
        match self.absent {}
    }
}

impl UiTransitionContextViewControllerKey {
    /// `UIKit.UITransitionContextViewControllerKey.init(rawValue:)`.
    #[cfg_attr(rydshift, rydshift_tool::apple(init = "init(rawValue:)"))]
    pub fn with_raw_value(
        platform: Platform,
        raw_value: &str,
    ) -> UiTransitionContextViewControllerKey {
        let _ = raw_value;
        platform.never()
    }

    /// `UIKit.UITransitionContextViewControllerKey.from`.
    #[cfg_attr(rydshift, rydshift_tool::apple(static_property = "from"))]
    pub fn from(platform: Platform) -> UiTransitionContextViewControllerKey {
        platform.never()
    }

    /// `UIKit.UITransitionContextViewControllerKey.to`.
    #[cfg_attr(rydshift, rydshift_tool::apple(static_property = "to"))]
    pub fn to(platform: Platform) -> UiTransitionContextViewControllerKey {
        platform.never()
    }
}

/// `UIKit.UITransitionContextViewKey`.
#[cfg_attr(
    rydshift,
    rydshift_tool::apple(structure = "UIKit.UITransitionContextViewKey")
)]
pub struct UiTransitionContextViewKey {
    pub(crate) absent: Absent,
}

impl Clone for UiTransitionContextViewKey {
    #[cfg_attr(rydshift, rydshift_tool::apple(identity))]
    fn clone(&self) -> Self {
        match self.absent {}
    }
}

impl UiTransitionContextViewKey {
    /// `UIKit.UITransitionContextViewKey.init(rawValue:)`.
    #[cfg_attr(rydshift, rydshift_tool::apple(init = "init(rawValue:)"))]
    pub fn with_raw_value(platform: Platform, raw_value: &str) -> UiTransitionContextViewKey {
        let _ = raw_value;
        platform.never()
    }

    /// `UIKit.UITransitionContextViewKey.from`.
    #[cfg_attr(rydshift, rydshift_tool::apple(static_property = "from"))]
    pub fn from(platform: Platform) -> UiTransitionContextViewKey {
        platform.never()
    }

    /// `UIKit.UITransitionContextViewKey.to`.
    #[cfg_attr(rydshift, rydshift_tool::apple(static_property = "to"))]
    pub fn to(platform: Platform) -> UiTransitionContextViewKey {
        platform.never()
    }
}

/// `UIKit.UIUpdateActionPhase`.
#[cfg_attr(
    rydshift,
    rydshift_tool::apple(
        class = "UIKit.UIUpdateActionPhase",
        main_actor,
        available = "iOS 18.0"
    )
)]
pub struct UiUpdateActionPhase {
    pub(crate) absent: Absent,
    /// Keeps the value on the main thread, which made it.
    local: PhantomData<*const ()>,
}

impl Clone for UiUpdateActionPhase {
    #[cfg_attr(rydshift, rydshift_tool::apple(identity))]
    fn clone(&self) -> Self {
        let _ = self.local;
        match self.absent {}
    }
}

impl UiUpdateActionPhase {
    /// The value as a `ObjectiveC.NSObject`, a class it descends from.
    #[cfg_attr(rydshift, rydshift_tool::apple(upcast))]
    pub fn as_ns_object(&self) -> NsObject {
        match self.absent {}
    }

    /// The value, where `object` is a `UIKit.UIUpdateActionPhase`.
    #[cfg_attr(rydshift, rydshift_tool::apple(downcast))]
    pub fn downcast(object: &NsObject) -> Option<UiUpdateActionPhase> {
        let _ = object;
        None
    }

    /// Whether `other` is the same object.
    #[cfg_attr(rydshift, rydshift_tool::apple(identical))]
    pub fn identical(&self, other: &UiUpdateActionPhase) -> bool {
        let _ = other;
        match self.absent {}
    }
}
