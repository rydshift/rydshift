// UIKit, the interface of iOS and Mac Catalyst.
//
// Written by `tooling/apple/` from the symbol graphs of Xcode build 17F42's SDKs:
// `pixi run generate:apple` writes it again; never edit it.

impl UiTraitToolbarItemPresentationSize {
    /// `UIKit.UITraitToolbarItemPresentationSize.defaultValue`.
    #[cfg_attr(rydshift, rydshift_tool::apple(static_property = "defaultValue"))]
    pub fn default_value(platform: Platform) -> UinsToolbarItemPresentationSize {
        platform.never()
    }

    /// `UIKit.UITraitToolbarItemPresentationSize.name`.
    #[cfg_attr(rydshift, rydshift_tool::apple(static_property = "name"))]
    pub fn name(platform: Platform) -> String {
        platform.never()
    }

    /// `UIKit.UITraitToolbarItemPresentationSize.identifier`.
    #[cfg_attr(rydshift, rydshift_tool::apple(static_property = "identifier"))]
    pub fn identifier(platform: Platform) -> String {
        platform.never()
    }

    /// `UIKit.UITraitToolbarItemPresentationSize.affectsColorAppearance`.
    #[cfg_attr(
        rydshift,
        rydshift_tool::apple(static_property = "affectsColorAppearance")
    )]
    pub fn affects_color_appearance(platform: Platform) -> bool {
        platform.never()
    }
}

/// `UIKit.UITraitTypesettingLanguage`.
#[cfg_attr(
    rydshift,
    rydshift_tool::apple(structure = "UIKit.UITraitTypesettingLanguage")
)]
pub struct UiTraitTypesettingLanguage {
    pub(crate) absent: Absent,
}

impl Clone for UiTraitTypesettingLanguage {
    #[cfg_attr(rydshift, rydshift_tool::apple(identity))]
    fn clone(&self) -> Self {
        match self.absent {}
    }
}

impl UiTraitTypesettingLanguage {
    /// `UIKit.UITraitTypesettingLanguage.defaultValue`.
    #[cfg_attr(rydshift, rydshift_tool::apple(static_property = "defaultValue"))]
    pub fn default_value(platform: Platform) -> Option<LocaleLanguage> {
        platform.never()
    }

    /// `UIKit.UITraitTypesettingLanguage.name`.
    #[cfg_attr(rydshift, rydshift_tool::apple(static_property = "name"))]
    pub fn name(platform: Platform) -> String {
        platform.never()
    }

    /// `UIKit.UITraitTypesettingLanguage.identifier`.
    #[cfg_attr(rydshift, rydshift_tool::apple(static_property = "identifier"))]
    pub fn identifier(platform: Platform) -> String {
        platform.never()
    }
}

/// `UIKit.UITraitUserInterfaceIdiom`.
#[cfg_attr(
    rydshift,
    rydshift_tool::apple(structure = "UIKit.UITraitUserInterfaceIdiom")
)]
pub struct UiTraitUserInterfaceIdiom {
    pub(crate) absent: Absent,
}

impl Clone for UiTraitUserInterfaceIdiom {
    #[cfg_attr(rydshift, rydshift_tool::apple(identity))]
    fn clone(&self) -> Self {
        match self.absent {}
    }
}

impl UiTraitUserInterfaceIdiom {
    /// `UIKit.UITraitUserInterfaceIdiom.defaultValue`.
    #[cfg_attr(rydshift, rydshift_tool::apple(static_property = "defaultValue"))]
    pub fn default_value(platform: Platform) -> UiUserInterfaceIdiom {
        platform.never()
    }

    /// `UIKit.UITraitUserInterfaceIdiom.name`.
    #[cfg_attr(rydshift, rydshift_tool::apple(static_property = "name"))]
    pub fn name(platform: Platform) -> String {
        platform.never()
    }

    /// `UIKit.UITraitUserInterfaceIdiom.identifier`.
    #[cfg_attr(rydshift, rydshift_tool::apple(static_property = "identifier"))]
    pub fn identifier(platform: Platform) -> String {
        platform.never()
    }

    /// `UIKit.UITraitUserInterfaceIdiom.affectsColorAppearance`.
    #[cfg_attr(
        rydshift,
        rydshift_tool::apple(static_property = "affectsColorAppearance")
    )]
    pub fn affects_color_appearance(platform: Platform) -> bool {
        platform.never()
    }
}

/// `UIKit.UITraitUserInterfaceLevel`.
#[cfg_attr(
    rydshift,
    rydshift_tool::apple(structure = "UIKit.UITraitUserInterfaceLevel")
)]
pub struct UiTraitUserInterfaceLevel {
    pub(crate) absent: Absent,
}

impl Clone for UiTraitUserInterfaceLevel {
    #[cfg_attr(rydshift, rydshift_tool::apple(identity))]
    fn clone(&self) -> Self {
        match self.absent {}
    }
}

impl UiTraitUserInterfaceLevel {
    /// `UIKit.UITraitUserInterfaceLevel.defaultValue`.
    #[cfg_attr(rydshift, rydshift_tool::apple(static_property = "defaultValue"))]
    pub fn default_value(platform: Platform) -> UiUserInterfaceLevel {
        platform.never()
    }

    /// `UIKit.UITraitUserInterfaceLevel.name`.
    #[cfg_attr(rydshift, rydshift_tool::apple(static_property = "name"))]
    pub fn name(platform: Platform) -> String {
        platform.never()
    }

    /// `UIKit.UITraitUserInterfaceLevel.identifier`.
    #[cfg_attr(rydshift, rydshift_tool::apple(static_property = "identifier"))]
    pub fn identifier(platform: Platform) -> String {
        platform.never()
    }

    /// `UIKit.UITraitUserInterfaceLevel.affectsColorAppearance`.
    #[cfg_attr(
        rydshift,
        rydshift_tool::apple(static_property = "affectsColorAppearance")
    )]
    pub fn affects_color_appearance(platform: Platform) -> bool {
        platform.never()
    }
}

/// `UIKit.UITraitUserInterfaceStyle`.
#[cfg_attr(
    rydshift,
    rydshift_tool::apple(structure = "UIKit.UITraitUserInterfaceStyle")
)]
pub struct UiTraitUserInterfaceStyle {
    pub(crate) absent: Absent,
}

impl Clone for UiTraitUserInterfaceStyle {
    #[cfg_attr(rydshift, rydshift_tool::apple(identity))]
    fn clone(&self) -> Self {
        match self.absent {}
    }
}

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
