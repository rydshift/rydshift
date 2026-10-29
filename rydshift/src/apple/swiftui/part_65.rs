// SwiftUI, the interface of every platform: SwiftUICore's views and SwiftUI's.
//
// Written by `tooling/apple/` from the symbol graphs of Xcode build 17F42's SDKs:
// `pixi run generate:apple` writes it again; never edit it.

impl MaterialActiveAppearance {
    /// `SwiftUICore.MaterialActiveAppearance.automatic`.
    #[cfg_attr(rydshift, rydshift_tool::apple(static_property = "automatic"))]
    pub fn automatic(platform: Platform) -> MaterialActiveAppearance {
        platform.never()
    }

    /// `SwiftUICore.MaterialActiveAppearance.active`.
    #[cfg_attr(rydshift, rydshift_tool::apple(static_property = "active"))]
    pub fn active(platform: Platform) -> MaterialActiveAppearance {
        platform.never()
    }

    /// `SwiftUICore.MaterialActiveAppearance.inactive`.
    #[cfg_attr(
        rydshift,
        rydshift_tool::apple(static_property = "inactive", available = "macOS 15.0")
    )]
    pub fn inactive(platform: Platform) -> MaterialActiveAppearance {
        platform.never()
    }

    /// `SwiftUICore.MaterialActiveAppearance.matchWindow`.
    #[cfg_attr(rydshift, rydshift_tool::apple(static_property = "matchWindow"))]
    pub fn match_window(platform: Platform) -> MaterialActiveAppearance {
        platform.never()
    }
}

/// `SwiftUI.MenuActionDismissBehavior`.
#[cfg_attr(
    rydshift,
    rydshift_tool::apple(structure = "SwiftUI.MenuActionDismissBehavior")
)]
pub struct MenuActionDismissBehavior {
    pub(crate) absent: Absent,
}

impl Clone for MenuActionDismissBehavior {
    #[cfg_attr(rydshift, rydshift_tool::apple(identity))]
    fn clone(&self) -> Self {
        match self.absent {}
    }
}

impl MenuActionDismissBehavior {
    /// `SwiftUI.MenuActionDismissBehavior.automatic`.
    #[cfg_attr(rydshift, rydshift_tool::apple(static_property = "automatic"))]
    pub fn automatic(platform: Platform) -> MenuActionDismissBehavior {
        platform.never()
    }

    /// `SwiftUI.MenuActionDismissBehavior.enabled`.
    #[cfg_attr(rydshift, rydshift_tool::apple(static_property = "enabled"))]
    pub fn enabled(platform: Platform) -> MenuActionDismissBehavior {
        platform.never()
    }

    /// `SwiftUI.MenuActionDismissBehavior.disabled`.
    #[cfg_attr(
        rydshift,
        rydshift_tool::apple(
            static_property = "disabled",
            available = "iOS 18.0, macCatalyst 18.0"
        )
    )]
    pub fn disabled(platform: Platform) -> MenuActionDismissBehavior {
        platform.never()
    }
}

/// `SwiftUI.MenuControlGroupStyle`.
#[cfg_attr(
    rydshift,
    rydshift_tool::apple(structure = "SwiftUI.MenuControlGroupStyle")
)]
pub struct MenuControlGroupStyle {
    pub(crate) absent: Absent,
}

impl Clone for MenuControlGroupStyle {
    #[cfg_attr(rydshift, rydshift_tool::apple(identity))]
    fn clone(&self) -> Self {
        match self.absent {}
    }
}

impl MenuControlGroupStyle {
    /// `SwiftUI.MenuControlGroupStyle.init()`.
    #[cfg_attr(rydshift, rydshift_tool::apple(init = "init()"))]
    pub fn new(platform: Platform) -> MenuControlGroupStyle {
        platform.never()
    }
}

/// `SwiftUI.MenuOrder`.
#[cfg_attr(rydshift, rydshift_tool::apple(structure = "SwiftUI.MenuOrder"))]
pub struct MenuOrder {
    pub(crate) absent: Absent,
}

impl Clone for MenuOrder {
    #[cfg_attr(rydshift, rydshift_tool::apple(identity))]
    fn clone(&self) -> Self {
        match self.absent {}
    }
}

impl MenuOrder {
    /// `SwiftUI.MenuOrder.automatic`.
    #[cfg_attr(rydshift, rydshift_tool::apple(static_property = "automatic"))]
    pub fn automatic(platform: Platform) -> MenuOrder {
        platform.never()
    }

    /// `SwiftUI.MenuOrder.fixed`.
    #[cfg_attr(rydshift, rydshift_tool::apple(static_property = "fixed"))]
    pub fn fixed(platform: Platform) -> MenuOrder {
        platform.never()
    }

    /// `SwiftUI.MenuOrder.hashValue`.
    #[cfg_attr(rydshift, rydshift_tool::apple(property = "hashValue"))]
    pub fn hash_value(&self) -> isize {
        match self.absent {}
    }

    /// `SwiftUI.MenuOrder.priority`.
    #[cfg_attr(
        rydshift,
        rydshift_tool::apple(
            static_property = "priority",
            available = "iOS 18.0, macCatalyst 18.0"
        )
    )]
    pub fn priority(platform: Platform) -> MenuOrder {
        platform.never()
    }
}

/// `SwiftUI.MenuPickerStyle`.
#[cfg_attr(rydshift, rydshift_tool::apple(structure = "SwiftUI.MenuPickerStyle"))]
pub struct MenuPickerStyle {
    pub(crate) absent: Absent,
}

impl Clone for MenuPickerStyle {
    #[cfg_attr(rydshift, rydshift_tool::apple(identity))]
    fn clone(&self) -> Self {
        match self.absent {}
    }
}

impl MenuPickerStyle {
    /// `SwiftUI.MenuPickerStyle.init()`.
    #[cfg_attr(rydshift, rydshift_tool::apple(init = "init()"))]
    pub fn new(platform: Platform) -> MenuPickerStyle {
        platform.never()
    }
}

/// `SwiftUI.MenuStyleConfiguration`.
#[cfg_attr(
    rydshift,
    rydshift_tool::apple(structure = "SwiftUI.MenuStyleConfiguration")
)]
pub struct MenuStyleConfiguration {
    pub(crate) absent: Absent,
}

impl Clone for MenuStyleConfiguration {
    #[cfg_attr(rydshift, rydshift_tool::apple(identity))]
    fn clone(&self) -> Self {
        match self.absent {}
    }
}

/// `SwiftUI.MenuStyleConfiguration.Content`.
#[cfg_attr(
    rydshift,
    rydshift_tool::apple(structure = "SwiftUI.MenuStyleConfiguration.Content")
)]
pub struct MenuStyleConfigurationContent {
    pub(crate) absent: Absent,
}

impl Clone for MenuStyleConfigurationContent {
    #[cfg_attr(rydshift, rydshift_tool::apple(identity))]
    fn clone(&self) -> Self {
        match self.absent {}
    }
}

/// `SwiftUI.MenuStyleConfiguration.Label`.
#[cfg_attr(
    rydshift,
    rydshift_tool::apple(structure = "SwiftUI.MenuStyleConfiguration.Label")
)]
pub struct MenuStyleConfigurationLabel {
    pub(crate) absent: Absent,
}

impl Clone for MenuStyleConfigurationLabel {
    #[cfg_attr(rydshift, rydshift_tool::apple(identity))]
    fn clone(&self) -> Self {
        match self.absent {}
    }
}

/// `SwiftUICore.MeshGradient`.
#[cfg_attr(rydshift, rydshift_tool::apple(structure = "SwiftUICore.MeshGradient"))]
pub struct MeshGradient {
    pub(crate) absent: Absent,
}

impl Clone for MeshGradient {
    #[cfg_attr(rydshift, rydshift_tool::apple(identity))]
    fn clone(&self) -> Self {
        match self.absent {}
    }
}
