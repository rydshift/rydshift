// SwiftUI, the interface of every platform: SwiftUICore's views and SwiftUI's.
//
// Written by `tooling/apple/` from the symbol graphs of Xcode build 17F42's SDKs:
// `pixi run generate:apple` writes it again; never edit it.

impl EmptyView {
    /// `SwiftUICore.EmptyView.init()`.
    #[cfg_attr(rydshift, rydshift_tool::apple(init = "init()"))]
    pub fn new(platform: Platform) -> EmptyView {
        platform.never()
    }
}

/// `SwiftUICore.EmptyVisualEffect`.
#[cfg_attr(
    rydshift,
    rydshift_tool::apple(structure = "SwiftUICore.EmptyVisualEffect")
)]
pub struct EmptyVisualEffect {
    pub(crate) absent: Absent,
}

impl Clone for EmptyVisualEffect {
    #[cfg_attr(rydshift, rydshift_tool::apple(identity))]
    fn clone(&self) -> Self {
        match self.absent {}
    }
}

impl EmptyVisualEffect {
    /// `SwiftUICore.EmptyVisualEffect.init()`.
    #[cfg_attr(rydshift, rydshift_tool::apple(init = "init()"))]
    pub fn new(platform: Platform) -> EmptyVisualEffect {
        platform.never()
    }
}

/// `SwiftUI.EmptyWidgetConfiguration`.
#[cfg_attr(
    rydshift,
    rydshift_tool::apple(structure = "SwiftUI.EmptyWidgetConfiguration")
)]
pub struct EmptyWidgetConfiguration {
    pub(crate) absent: Absent,
}

impl Clone for EmptyWidgetConfiguration {
    #[cfg_attr(rydshift, rydshift_tool::apple(identity))]
    fn clone(&self) -> Self {
        match self.absent {}
    }
}

impl EmptyWidgetConfiguration {
    /// `SwiftUI.EmptyWidgetConfiguration.init()`.
    #[cfg_attr(rydshift, rydshift_tool::apple(init = "init()"))]
    pub fn new(platform: Platform) -> EmptyWidgetConfiguration {
        platform.never()
    }
}

/// `SwiftUICore.EnabledTextSelectability`.
#[cfg_attr(
    rydshift,
    rydshift_tool::apple(structure = "SwiftUICore.EnabledTextSelectability")
)]
pub struct EnabledTextSelectability {
    pub(crate) absent: Absent,
}

impl Clone for EnabledTextSelectability {
    #[cfg_attr(rydshift, rydshift_tool::apple(identity))]
    fn clone(&self) -> Self {
        match self.absent {}
    }
}

impl EnabledTextSelectability {
    /// `SwiftUICore.EnabledTextSelectability.allowsSelection`.
    #[cfg_attr(rydshift, rydshift_tool::apple(static_property = "allowsSelection"))]
    pub fn allows_selection(platform: Platform) -> bool {
        platform.never()
    }
}

/// `SwiftUICore.EnvironmentValues`.
#[cfg_attr(
    rydshift,
    rydshift_tool::apple(structure = "SwiftUICore.EnvironmentValues")
)]
pub struct EnvironmentValues {
    pub(crate) absent: Absent,
}

impl Clone for EnvironmentValues {
    #[cfg_attr(rydshift, rydshift_tool::apple(identity))]
    fn clone(&self) -> Self {
        match self.absent {}
    }
}

impl EnvironmentValues {
    /// `SwiftUICore.EnvironmentValues.accessibilityLargeContentViewerEnabled`.
    #[cfg_attr(
        rydshift,
        rydshift_tool::apple(
            property = "accessibilityLargeContentViewerEnabled",
            module = "SwiftUI"
        )
    )]
    pub fn accessibility_large_content_viewer_enabled(&self) -> bool {
        match self.absent {}
    }

    /// `SwiftUICore.EnvironmentValues.accessibilityAssistiveAccessEnabled`.
    #[cfg_attr(
        rydshift,
        rydshift_tool::apple(property = "accessibilityAssistiveAccessEnabled", module = "SwiftUI")
    )]
    pub fn accessibility_assistive_access_enabled(&self) -> bool {
        match self.absent {}
    }

    /// `SwiftUICore.EnvironmentValues.accessibilityVoiceOverEnabled`.
    #[cfg_attr(
        rydshift,
        rydshift_tool::apple(property = "accessibilityVoiceOverEnabled", module = "SwiftUI")
    )]
    pub fn accessibility_voice_over_enabled(&self) -> bool {
        match self.absent {}
    }

    /// `SwiftUICore.EnvironmentValues.accessibilitySwitchControlEnabled`.
    #[cfg_attr(
        rydshift,
        rydshift_tool::apple(property = "accessibilitySwitchControlEnabled", module = "SwiftUI")
    )]
    pub fn accessibility_switch_control_enabled(&self) -> bool {
        match self.absent {}
    }

    /// `SwiftUICore.EnvironmentValues.supportsMultipleWindows`.
    #[cfg_attr(
        rydshift,
        rydshift_tool::apple(property = "supportsMultipleWindows", module = "SwiftUI")
    )]
    pub fn supports_multiple_windows(&self) -> bool {
        match self.absent {}
    }

    /// `SwiftUICore.EnvironmentValues.dismiss`.
    #[cfg_attr(
        rydshift,
        rydshift_tool::apple(property = "dismiss", module = "SwiftUI")
    )]
    pub fn dismiss(&self) -> DismissAction {
        match self.absent {}
    }

    /// `SwiftUICore.EnvironmentValues.isPresented`.
    #[cfg_attr(
        rydshift,
        rydshift_tool::apple(property = "isPresented", module = "SwiftUI")
    )]
    pub fn is_presented(&self) -> bool {
        match self.absent {}
    }

    /// `SwiftUICore.EnvironmentValues.writingToolsBehavior`.
    #[cfg_attr(
        rydshift,
        rydshift_tool::apple(property = "writingToolsBehavior", module = "SwiftUI")
    )]
    pub fn writing_tools_behavior(&self) -> Option<WritingToolsBehavior> {
        match self.absent {}
    }

    /// `SwiftUICore.EnvironmentValues.openWindow`.
    #[cfg_attr(
        rydshift,
        rydshift_tool::apple(property = "openWindow", module = "SwiftUI")
    )]
    pub fn open_window(&self) -> OpenWindowAction {
        match self.absent {}
    }

    /// `SwiftUICore.EnvironmentValues.newDocument`.
    #[cfg_attr(
        rydshift,
        rydshift_tool::apple(
            property = "newDocument",
            available = "macOS 15.0",
            module = "SwiftUI"
        )
    )]
    pub fn new_document(&self) -> NewDocumentAction {
        match self.absent {}
    }
}
