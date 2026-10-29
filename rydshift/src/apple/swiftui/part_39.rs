// SwiftUI, the interface of every platform: SwiftUICore's views and SwiftUI's.
//
// Written by `tooling/apple/` from the symbol graphs of Xcode build 17F42's SDKs:
// `pixi run generate:apple` writes it again; never edit it.

impl<Value> Environment<Value> {
    /// `SwiftUI.Environment.wrappedValue`.
    #[cfg_attr(rydshift, rydshift_tool::apple(property = "wrappedValue"))]
    pub fn wrapped_value(&self) -> Value
    where
        Value: Copy,
    {
        match self.absent {}
    }
}

/// `SwiftUI.EnvironmentValues`.
#[cfg_attr(
    rydshift,
    rydshift_tool::apple(structure = "SwiftUI.EnvironmentValues")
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
    /// `SwiftUI.EnvironmentValues.accessibilityLargeContentViewerEnabled`.
    #[cfg_attr(
        rydshift,
        rydshift_tool::apple(property = "accessibilityLargeContentViewerEnabled")
    )]
    pub fn accessibility_large_content_viewer_enabled(&self) -> bool {
        match self.absent {}
    }

    /// `SwiftUI.EnvironmentValues.accessibilityAssistiveAccessEnabled`.
    #[cfg_attr(
        rydshift,
        rydshift_tool::apple(property = "accessibilityAssistiveAccessEnabled")
    )]
    pub fn accessibility_assistive_access_enabled(&self) -> bool {
        match self.absent {}
    }

    /// `SwiftUI.EnvironmentValues.accessibilityVoiceOverEnabled`.
    #[cfg_attr(
        rydshift,
        rydshift_tool::apple(property = "accessibilityVoiceOverEnabled")
    )]
    pub fn accessibility_voice_over_enabled(&self) -> bool {
        match self.absent {}
    }

    /// `SwiftUI.EnvironmentValues.accessibilitySwitchControlEnabled`.
    #[cfg_attr(
        rydshift,
        rydshift_tool::apple(property = "accessibilitySwitchControlEnabled")
    )]
    pub fn accessibility_switch_control_enabled(&self) -> bool {
        match self.absent {}
    }

    /// `SwiftUI.EnvironmentValues.supportsMultipleWindows`.
    #[cfg_attr(rydshift, rydshift_tool::apple(property = "supportsMultipleWindows"))]
    pub fn supports_multiple_windows(&self) -> bool {
        match self.absent {}
    }

    /// `SwiftUI.EnvironmentValues.dismiss`.
    #[cfg_attr(rydshift, rydshift_tool::apple(property = "dismiss"))]
    pub fn dismiss(&self) -> DismissAction {
        match self.absent {}
    }

    /// `SwiftUI.EnvironmentValues.isPresented`.
    #[cfg_attr(rydshift, rydshift_tool::apple(property = "isPresented"))]
    pub fn is_presented(&self) -> bool {
        match self.absent {}
    }

    /// `SwiftUI.EnvironmentValues.writingToolsBehavior`.
    #[cfg_attr(rydshift, rydshift_tool::apple(property = "writingToolsBehavior"))]
    pub fn writing_tools_behavior(&self) -> Option<WritingToolsBehavior> {
        match self.absent {}
    }

    /// `SwiftUI.EnvironmentValues.openWindow`.
    #[cfg_attr(rydshift, rydshift_tool::apple(property = "openWindow"))]
    pub fn open_window(&self) -> OpenWindowAction {
        match self.absent {}
    }

    /// `SwiftUI.EnvironmentValues.newDocument`.
    #[cfg_attr(
        rydshift,
        rydshift_tool::apple(property = "newDocument", available = "macOS 15.0")
    )]
    pub fn new_document(&self) -> NewDocumentAction {
        match self.absent {}
    }
}

impl EnvironmentValues {
    /// `SwiftUI.EnvironmentValues.openDocument`.
    #[cfg_attr(
        rydshift,
        rydshift_tool::apple(property = "openDocument", available = "macOS 15.0")
    )]
    pub fn open_document(&self) -> OpenDocumentAction {
        match self.absent {}
    }

    /// `SwiftUI.EnvironmentValues.menuOrder`.
    #[cfg_attr(rydshift, rydshift_tool::apple(property = "menuOrder"))]
    pub fn menu_order(&self) -> MenuOrder {
        match self.absent {}
    }

    /// Sets `SwiftUI.EnvironmentValues.menuOrder`.
    #[cfg_attr(rydshift, rydshift_tool::apple(property = "menuOrder", set))]
    pub fn set_menu_order(&mut self, value: &MenuOrder) {
        let _ = value;
        match self.absent {}
    }

    /// `SwiftUI.EnvironmentValues.springLoadingBehavior`.
    #[cfg_attr(rydshift, rydshift_tool::apple(property = "springLoadingBehavior"))]
    pub fn spring_loading_behavior(&self) -> SpringLoadingBehavior {
        match self.absent {}
    }

    /// `SwiftUI.EnvironmentValues.isTabBarShowingSections`.
    #[cfg_attr(rydshift, rydshift_tool::apple(property = "isTabBarShowingSections"))]
    pub fn is_tab_bar_showing_sections(&self) -> bool {
        match self.absent {}
    }

    /// `SwiftUI.EnvironmentValues.tabBarPlacement`.
    #[cfg_attr(rydshift, rydshift_tool::apple(property = "tabBarPlacement"))]
    pub fn tab_bar_placement(&self) -> Option<TabBarPlacement> {
        match self.absent {}
    }

    /// `SwiftUI.EnvironmentValues.scenePhase`.
    #[cfg_attr(rydshift, rydshift_tool::apple(property = "scenePhase"))]
    pub fn scene_phase(&self) -> ScenePhase {
        match self.absent {}
    }

    /// Sets `SwiftUI.EnvironmentValues.scenePhase`.
    #[cfg_attr(rydshift, rydshift_tool::apple(property = "scenePhase", set))]
    pub fn set_scene_phase(&mut self, value: ScenePhase) {
        let _ = value;
        match self.absent {}
    }

    /// `SwiftUI.EnvironmentValues.defaultMinListRowHeight`.
    #[cfg_attr(rydshift, rydshift_tool::apple(property = "defaultMinListRowHeight"))]
    pub fn default_min_list_row_height(&self) -> f64 {
        match self.absent {}
    }

    /// Sets `SwiftUI.EnvironmentValues.defaultMinListRowHeight`.
    #[cfg_attr(
        rydshift,
        rydshift_tool::apple(property = "defaultMinListRowHeight", set)
    )]
    pub fn set_default_min_list_row_height(&mut self, value: f64) {
        let _ = value;
        match self.absent {}
    }
}
