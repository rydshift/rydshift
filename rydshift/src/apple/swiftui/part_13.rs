// SwiftUI, the interface of every platform: SwiftUICore's views and SwiftUI's.
//
// Written by `tooling/apple/` from the symbol graphs of Xcode build 17F42's SDKs:
// `pixi run generate:apple` writes it again; never edit it.

impl BlurReplaceTransition {
    /// `SwiftUICore.BlurReplaceTransition.configuration`.
    #[cfg_attr(rydshift, rydshift_tool::apple(property = "configuration", main_actor))]
    pub fn configuration(&self, main: MainThread) -> BlurReplaceTransitionConfiguration {
        main.never()
    }

    /// Sets `SwiftUICore.BlurReplaceTransition.configuration`.
    #[cfg_attr(
        rydshift,
        rydshift_tool::apple(property = "configuration", set, main_actor)
    )]
    pub fn set_configuration(
        &mut self,
        main: MainThread,
        value: &BlurReplaceTransitionConfiguration,
    ) {
        let _ = value;
        main.never()
    }

    /// `SwiftUICore.BlurReplaceTransition.init(configuration:)`.
    #[cfg_attr(
        rydshift,
        rydshift_tool::apple(init = "init(configuration:)", main_actor)
    )]
    pub fn with_configuration(
        main: MainThread,
        configuration: &BlurReplaceTransitionConfiguration,
    ) -> BlurReplaceTransition {
        let _ = configuration;
        main.never()
    }
}

/// `SwiftUICore.BlurReplaceTransition.Configuration`.
#[cfg_attr(
    rydshift,
    rydshift_tool::apple(structure = "SwiftUICore.BlurReplaceTransition.Configuration")
)]
pub struct BlurReplaceTransitionConfiguration {
    pub(crate) absent: Absent,
}

impl Clone for BlurReplaceTransitionConfiguration {
    #[cfg_attr(rydshift, rydshift_tool::apple(identity))]
    fn clone(&self) -> Self {
        match self.absent {}
    }
}

impl BlurReplaceTransitionConfiguration {
    /// `SwiftUICore.BlurReplaceTransition.Configuration.downUp`.
    #[cfg_attr(rydshift, rydshift_tool::apple(static_property = "downUp", main_actor))]
    pub fn down_up(main: MainThread) -> BlurReplaceTransitionConfiguration {
        main.never()
    }

    /// `SwiftUICore.BlurReplaceTransition.Configuration.upUp`.
    #[cfg_attr(rydshift, rydshift_tool::apple(static_property = "upUp", main_actor))]
    pub fn up_up(main: MainThread) -> BlurReplaceTransitionConfiguration {
        main.never()
    }
}

/// `SwiftUI.BorderedButtonStyle`.
#[cfg_attr(
    rydshift,
    rydshift_tool::apple(structure = "SwiftUI.BorderedButtonStyle")
)]
pub struct BorderedButtonStyle {
    pub(crate) absent: Absent,
}

impl Clone for BorderedButtonStyle {
    #[cfg_attr(rydshift, rydshift_tool::apple(identity))]
    fn clone(&self) -> Self {
        match self.absent {}
    }
}

impl BorderedButtonStyle {
    /// `SwiftUI.BorderedButtonStyle.init()`.
    #[cfg_attr(rydshift, rydshift_tool::apple(init = "init()"))]
    pub fn new(platform: Platform) -> BorderedButtonStyle {
        platform.never()
    }
}

/// `SwiftUI.BorderedListStyle`.
#[cfg_attr(
    rydshift,
    rydshift_tool::apple(structure = "SwiftUI.BorderedListStyle", available = "macOS 15.0")
)]
pub struct BorderedListStyle {
    pub(crate) absent: Absent,
}

impl Clone for BorderedListStyle {
    #[cfg_attr(rydshift, rydshift_tool::apple(identity))]
    fn clone(&self) -> Self {
        match self.absent {}
    }
}

impl BorderedListStyle {
    /// `SwiftUI.BorderedListStyle.init()`.
    #[cfg_attr(
        rydshift,
        rydshift_tool::apple(init = "init()", available = "macOS 15.0")
    )]
    pub fn new(platform: Platform) -> BorderedListStyle {
        platform.never()
    }
}

/// `SwiftUI.BorderedProminentButtonStyle`.
#[cfg_attr(
    rydshift,
    rydshift_tool::apple(structure = "SwiftUI.BorderedProminentButtonStyle")
)]
pub struct BorderedProminentButtonStyle {
    pub(crate) absent: Absent,
}

impl Clone for BorderedProminentButtonStyle {
    #[cfg_attr(rydshift, rydshift_tool::apple(identity))]
    fn clone(&self) -> Self {
        match self.absent {}
    }
}

impl BorderedProminentButtonStyle {
    /// `SwiftUI.BorderedProminentButtonStyle.init()`.
    #[cfg_attr(rydshift, rydshift_tool::apple(init = "init()"))]
    pub fn new(platform: Platform) -> BorderedProminentButtonStyle {
        platform.never()
    }
}

/// `SwiftUI.BorderedTableStyle`.
#[cfg_attr(
    rydshift,
    rydshift_tool::apple(structure = "SwiftUI.BorderedTableStyle", available = "macOS 15.0")
)]
pub struct BorderedTableStyle {
    pub(crate) absent: Absent,
}

impl Clone for BorderedTableStyle {
    #[cfg_attr(rydshift, rydshift_tool::apple(identity))]
    fn clone(&self) -> Self {
        match self.absent {}
    }
}

impl BorderedTableStyle {
    /// `SwiftUI.BorderedTableStyle.init()`.
    #[cfg_attr(
        rydshift,
        rydshift_tool::apple(init = "init()", available = "macOS 15.0")
    )]
    pub fn new(platform: Platform) -> BorderedTableStyle {
        platform.never()
    }
}

/// `SwiftUI.BorderlessButtonStyle`.
#[cfg_attr(
    rydshift,
    rydshift_tool::apple(structure = "SwiftUI.BorderlessButtonStyle")
)]
pub struct BorderlessButtonStyle {
    pub(crate) absent: Absent,
}

impl Clone for BorderlessButtonStyle {
    #[cfg_attr(rydshift, rydshift_tool::apple(identity))]
    fn clone(&self) -> Self {
        match self.absent {}
    }
}

impl BorderlessButtonStyle {
    /// `SwiftUI.BorderlessButtonStyle.init()`.
    #[cfg_attr(rydshift, rydshift_tool::apple(init = "init()"))]
    pub fn new(platform: Platform) -> BorderlessButtonStyle {
        platform.never()
    }
}

/// `SwiftUI.ButtonBorderShape`.
#[cfg_attr(
    rydshift,
    rydshift_tool::apple(structure = "SwiftUI.ButtonBorderShape")
)]
pub struct ButtonBorderShape {
    pub(crate) absent: Absent,
}

impl Clone for ButtonBorderShape {
    #[cfg_attr(rydshift, rydshift_tool::apple(identity))]
    fn clone(&self) -> Self {
        match self.absent {}
    }
}
