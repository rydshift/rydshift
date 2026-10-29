// SwiftUI, the interface of every platform: SwiftUICore's views and SwiftUI's.
//
// Written by `tooling/apple/` from the symbol graphs of Xcode build 17F42's SDKs:
// `pixi run generate:apple` writes it again; never edit it.

impl WindowInteractionBehavior {
    /// `SwiftUI.WindowInteractionBehavior.automatic`.
    #[cfg_attr(
        rydshift,
        rydshift_tool::apple(static_property = "automatic", available = "macOS 15.0")
    )]
    pub fn automatic(platform: Platform) -> WindowInteractionBehavior {
        platform.never()
    }

    /// `SwiftUI.WindowInteractionBehavior.enabled`.
    #[cfg_attr(
        rydshift,
        rydshift_tool::apple(static_property = "enabled", available = "macOS 15.0")
    )]
    pub fn enabled(platform: Platform) -> WindowInteractionBehavior {
        platform.never()
    }

    /// `SwiftUI.WindowInteractionBehavior.disabled`.
    #[cfg_attr(
        rydshift,
        rydshift_tool::apple(static_property = "disabled", available = "macOS 15.0")
    )]
    pub fn disabled(platform: Platform) -> WindowInteractionBehavior {
        platform.never()
    }
}

/// `SwiftUI.WindowLayoutRoot`.
#[cfg_attr(
    rydshift,
    rydshift_tool::apple(structure = "SwiftUI.WindowLayoutRoot", available = "macOS 15.0")
)]
pub struct WindowLayoutRoot {
    pub(crate) absent: Absent,
}

impl Clone for WindowLayoutRoot {
    #[cfg_attr(rydshift, rydshift_tool::apple(identity))]
    fn clone(&self) -> Self {
        match self.absent {}
    }
}

impl WindowLayoutRoot {
    /// `SwiftUI.WindowLayoutRoot.sizeThatFits(_:)`.
    #[cfg_attr(
        rydshift,
        rydshift_tool::apple(method = "sizeThatFits(_:)", available = "macOS 15.0")
    )]
    pub fn size_that_fits(&self, proposal: &ProposedViewSize) -> CgSize {
        let _ = proposal;
        match self.absent {}
    }
}

/// `SwiftUI.WindowLevel`.
#[cfg_attr(
    rydshift,
    rydshift_tool::apple(structure = "SwiftUI.WindowLevel", available = "macOS 15.0")
)]
pub struct WindowLevel {
    pub(crate) absent: Absent,
}

impl Clone for WindowLevel {
    #[cfg_attr(rydshift, rydshift_tool::apple(identity))]
    fn clone(&self) -> Self {
        match self.absent {}
    }
}

impl WindowLevel {
    /// `SwiftUI.WindowLevel.automatic`.
    #[cfg_attr(
        rydshift,
        rydshift_tool::apple(static_property = "automatic", available = "macOS 15.0")
    )]
    pub fn automatic(platform: Platform) -> WindowLevel {
        platform.never()
    }

    /// `SwiftUI.WindowLevel.desktop`.
    #[cfg_attr(
        rydshift,
        rydshift_tool::apple(static_property = "desktop", available = "macOS 15.0")
    )]
    pub fn desktop(platform: Platform) -> WindowLevel {
        platform.never()
    }

    /// `SwiftUI.WindowLevel.floating`.
    #[cfg_attr(
        rydshift,
        rydshift_tool::apple(static_property = "floating", available = "macOS 15.0")
    )]
    pub fn floating(platform: Platform) -> WindowLevel {
        platform.never()
    }

    /// `SwiftUI.WindowLevel.normal`.
    #[cfg_attr(
        rydshift,
        rydshift_tool::apple(static_property = "normal", available = "macOS 15.0")
    )]
    pub fn normal(platform: Platform) -> WindowLevel {
        platform.never()
    }

    /// `SwiftUI.WindowLevel.hashValue`.
    #[cfg_attr(
        rydshift,
        rydshift_tool::apple(property = "hashValue", available = "macOS 15.0")
    )]
    pub fn hash_value(&self) -> isize {
        match self.absent {}
    }
}

/// `SwiftUI.WindowManagerRole`.
#[cfg_attr(
    rydshift,
    rydshift_tool::apple(structure = "SwiftUI.WindowManagerRole")
)]
pub struct WindowManagerRole {
    pub(crate) absent: Absent,
}

impl Clone for WindowManagerRole {
    #[cfg_attr(rydshift, rydshift_tool::apple(identity))]
    fn clone(&self) -> Self {
        match self.absent {}
    }
}

impl WindowManagerRole {
    /// `SwiftUI.WindowManagerRole.automatic`.
    #[cfg_attr(rydshift, rydshift_tool::apple(static_property = "automatic"))]
    pub fn automatic(platform: Platform) -> WindowManagerRole {
        platform.never()
    }

    /// `SwiftUI.WindowManagerRole.principal`.
    #[cfg_attr(
        rydshift,
        rydshift_tool::apple(static_property = "principal", available = "macOS 15.0")
    )]
    pub fn principal(platform: Platform) -> WindowManagerRole {
        platform.never()
    }

    /// `SwiftUI.WindowManagerRole.associated`.
    #[cfg_attr(
        rydshift,
        rydshift_tool::apple(static_property = "associated", available = "macOS 15.0")
    )]
    pub fn associated(platform: Platform) -> WindowManagerRole {
        platform.never()
    }
}

/// `SwiftUI.WindowMenuBarExtraStyle`.
#[cfg_attr(
    rydshift,
    rydshift_tool::apple(
        structure = "SwiftUI.WindowMenuBarExtraStyle",
        available = "macOS 15.0"
    )
)]
pub struct WindowMenuBarExtraStyle {
    pub(crate) absent: Absent,
}

impl Clone for WindowMenuBarExtraStyle {
    #[cfg_attr(rydshift, rydshift_tool::apple(identity))]
    fn clone(&self) -> Self {
        match self.absent {}
    }
}

impl WindowMenuBarExtraStyle {
    /// `SwiftUI.WindowMenuBarExtraStyle.init()`.
    #[cfg_attr(
        rydshift,
        rydshift_tool::apple(init = "init()", available = "macOS 15.0")
    )]
    pub fn new(platform: Platform) -> WindowMenuBarExtraStyle {
        platform.never()
    }
}

/// `SwiftUI.WindowPlacement`.
#[cfg_attr(
    rydshift,
    rydshift_tool::apple(structure = "SwiftUI.WindowPlacement", available = "macOS 15.0")
)]
pub struct WindowPlacement {
    pub(crate) absent: Absent,
}

impl Clone for WindowPlacement {
    #[cfg_attr(rydshift, rydshift_tool::apple(identity))]
    fn clone(&self) -> Self {
        match self.absent {}
    }
}
