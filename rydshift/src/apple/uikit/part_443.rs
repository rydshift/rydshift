// UIKit, the interface of iOS and Mac Catalyst.
//
// Written by `tooling/apple/` from the symbol graphs of Xcode build 17F42's SDKs:
// `pixi run generate:apple` writes it again; never edit it.

impl UiTraitDisplayScale {
    /// `UIKit.UITraitDisplayScale.defaultValue`.
    #[cfg_attr(rydshift, rydshift_tool::apple(static_property = "defaultValue"))]
    pub fn default_value(platform: Platform) -> f64 {
        platform.never()
    }

    /// `UIKit.UITraitDisplayScale.name`.
    #[cfg_attr(rydshift, rydshift_tool::apple(static_property = "name"))]
    pub fn name(platform: Platform) -> String {
        platform.never()
    }

    /// `UIKit.UITraitDisplayScale.identifier`.
    #[cfg_attr(rydshift, rydshift_tool::apple(static_property = "identifier"))]
    pub fn identifier(platform: Platform) -> String {
        platform.never()
    }

    /// `UIKit.UITraitDisplayScale.affectsColorAppearance`.
    #[cfg_attr(
        rydshift,
        rydshift_tool::apple(static_property = "affectsColorAppearance")
    )]
    pub fn affects_color_appearance(platform: Platform) -> bool {
        platform.never()
    }
}

/// `any UIKit.UITraitEnvironment`.
#[cfg_attr(
    rydshift,
    rydshift_tool::apple(protocol = "UIKit.UITraitEnvironment", main_actor)
)]
pub struct AnyUiTraitEnvironment {
    pub(crate) absent: Absent,
    /// Keeps the value on the main thread, which made it.
    local: PhantomData<*const ()>,
}

impl Clone for AnyUiTraitEnvironment {
    #[cfg_attr(rydshift, rydshift_tool::apple(identity))]
    fn clone(&self) -> Self {
        let _ = self.local;
        match self.absent {}
    }
}

impl AnyUiTraitEnvironment {
    /// Whether `other` is the same object.
    #[cfg_attr(rydshift, rydshift_tool::apple(identical))]
    pub fn identical(&self, other: &AnyUiTraitEnvironment) -> bool {
        let _ = other;
        match self.absent {}
    }
}

/// `UIKit.UITraitEnvironmentLayoutDirection`.
#[cfg_attr(
    rydshift,
    rydshift_tool::apple(raw = "UIKit.UITraitEnvironmentLayoutDirection")
)]
#[derive(Clone, Copy, PartialEq, Eq, Hash, Debug)]
pub struct UiTraitEnvironmentLayoutDirection(pub isize);

impl UiTraitEnvironmentLayoutDirection {
    /// `UIKit.UITraitEnvironmentLayoutDirection.unspecified`.
    pub const UNSPECIFIED: UiTraitEnvironmentLayoutDirection =
        UiTraitEnvironmentLayoutDirection(-1);

    /// `UIKit.UITraitEnvironmentLayoutDirection.leftToRight`.
    pub const LEFT_TO_RIGHT: UiTraitEnvironmentLayoutDirection =
        UiTraitEnvironmentLayoutDirection(0);

    /// `UIKit.UITraitEnvironmentLayoutDirection.rightToLeft`.
    pub const RIGHT_TO_LEFT: UiTraitEnvironmentLayoutDirection =
        UiTraitEnvironmentLayoutDirection(1);
}

/// `UIKit.UITraitForceTouchCapability`.
#[cfg_attr(
    rydshift,
    rydshift_tool::apple(structure = "UIKit.UITraitForceTouchCapability")
)]
pub struct UiTraitForceTouchCapability {
    pub(crate) absent: Absent,
}

impl Clone for UiTraitForceTouchCapability {
    #[cfg_attr(rydshift, rydshift_tool::apple(identity))]
    fn clone(&self) -> Self {
        match self.absent {}
    }
}

impl UiTraitForceTouchCapability {
    /// `UIKit.UITraitForceTouchCapability.defaultValue`.
    #[cfg_attr(rydshift, rydshift_tool::apple(static_property = "defaultValue"))]
    pub fn default_value(platform: Platform) -> UiForceTouchCapability {
        platform.never()
    }

    /// `UIKit.UITraitForceTouchCapability.name`.
    #[cfg_attr(rydshift, rydshift_tool::apple(static_property = "name"))]
    pub fn name(platform: Platform) -> String {
        platform.never()
    }

    /// `UIKit.UITraitForceTouchCapability.identifier`.
    #[cfg_attr(rydshift, rydshift_tool::apple(static_property = "identifier"))]
    pub fn identifier(platform: Platform) -> String {
        platform.never()
    }

    /// `UIKit.UITraitForceTouchCapability.affectsColorAppearance`.
    #[cfg_attr(
        rydshift,
        rydshift_tool::apple(static_property = "affectsColorAppearance")
    )]
    pub fn affects_color_appearance(platform: Platform) -> bool {
        platform.never()
    }
}

/// `UIKit.UITraitHorizontalSizeClass`.
#[cfg_attr(
    rydshift,
    rydshift_tool::apple(structure = "UIKit.UITraitHorizontalSizeClass")
)]
pub struct UiTraitHorizontalSizeClass {
    pub(crate) absent: Absent,
}

impl Clone for UiTraitHorizontalSizeClass {
    #[cfg_attr(rydshift, rydshift_tool::apple(identity))]
    fn clone(&self) -> Self {
        match self.absent {}
    }
}

impl UiTraitHorizontalSizeClass {
    /// `UIKit.UITraitHorizontalSizeClass.defaultValue`.
    #[cfg_attr(rydshift, rydshift_tool::apple(static_property = "defaultValue"))]
    pub fn default_value(platform: Platform) -> UiUserInterfaceSizeClass {
        platform.never()
    }

    /// `UIKit.UITraitHorizontalSizeClass.name`.
    #[cfg_attr(rydshift, rydshift_tool::apple(static_property = "name"))]
    pub fn name(platform: Platform) -> String {
        platform.never()
    }

    /// `UIKit.UITraitHorizontalSizeClass.identifier`.
    #[cfg_attr(rydshift, rydshift_tool::apple(static_property = "identifier"))]
    pub fn identifier(platform: Platform) -> String {
        platform.never()
    }

    /// `UIKit.UITraitHorizontalSizeClass.affectsColorAppearance`.
    #[cfg_attr(
        rydshift,
        rydshift_tool::apple(static_property = "affectsColorAppearance")
    )]
    pub fn affects_color_appearance(platform: Platform) -> bool {
        platform.never()
    }
}

/// `UIKit.UITraitImageDynamicRange`.
#[cfg_attr(
    rydshift,
    rydshift_tool::apple(structure = "UIKit.UITraitImageDynamicRange")
)]
pub struct UiTraitImageDynamicRange {
    pub(crate) absent: Absent,
}

impl Clone for UiTraitImageDynamicRange {
    #[cfg_attr(rydshift, rydshift_tool::apple(identity))]
    fn clone(&self) -> Self {
        match self.absent {}
    }
}

impl UiTraitImageDynamicRange {
    /// `UIKit.UITraitImageDynamicRange.defaultValue`.
    #[cfg_attr(rydshift, rydshift_tool::apple(static_property = "defaultValue"))]
    pub fn default_value(platform: Platform) -> UiImageDynamicRange {
        platform.never()
    }

    /// `UIKit.UITraitImageDynamicRange.name`.
    #[cfg_attr(rydshift, rydshift_tool::apple(static_property = "name"))]
    pub fn name(platform: Platform) -> String {
        platform.never()
    }

    /// `UIKit.UITraitImageDynamicRange.identifier`.
    #[cfg_attr(rydshift, rydshift_tool::apple(static_property = "identifier"))]
    pub fn identifier(platform: Platform) -> String {
        platform.never()
    }

    /// `UIKit.UITraitImageDynamicRange.affectsColorAppearance`.
    #[cfg_attr(
        rydshift,
        rydshift_tool::apple(static_property = "affectsColorAppearance")
    )]
    pub fn affects_color_appearance(platform: Platform) -> bool {
        platform.never()
    }
}

/// `UIKit.UITraitLayoutDirection`.
#[cfg_attr(
    rydshift,
    rydshift_tool::apple(structure = "UIKit.UITraitLayoutDirection")
)]
pub struct UiTraitLayoutDirection {
    pub(crate) absent: Absent,
}

impl Clone for UiTraitLayoutDirection {
    #[cfg_attr(rydshift, rydshift_tool::apple(identity))]
    fn clone(&self) -> Self {
        match self.absent {}
    }
}
