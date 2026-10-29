// SwiftUI, the interface of every platform: SwiftUICore's views and SwiftUI's.
//
// Written by `tooling/apple/` from the symbol graphs of Xcode build 17F42's SDKs:
// `pixi run generate:apple` writes it again; never edit it.

impl EnvironmentValues {
    /// `SwiftUICore.EnvironmentValues.menuIndicatorVisibility`.
    #[cfg_attr(
        rydshift,
        rydshift_tool::apple(property = "menuIndicatorVisibility", module = "SwiftUI")
    )]
    pub fn menu_indicator_visibility(&self) -> Visibility {
        match self.absent {}
    }

    /// Sets `SwiftUICore.EnvironmentValues.menuIndicatorVisibility`.
    #[cfg_attr(
        rydshift,
        rydshift_tool::apple(property = "menuIndicatorVisibility", set, module = "SwiftUI")
    )]
    pub fn set_menu_indicator_visibility(&mut self, value: Visibility) {
        let _ = value;
        match self.absent {}
    }

    /// `SwiftUICore.EnvironmentValues.keyboardShortcut`.
    #[cfg_attr(
        rydshift,
        rydshift_tool::apple(property = "keyboardShortcut", module = "SwiftUI")
    )]
    pub fn keyboard_shortcut(&self) -> Option<KeyboardShortcut> {
        match self.absent {}
    }

    /// `SwiftUICore.EnvironmentValues.autocorrectionDisabled`.
    #[cfg_attr(
        rydshift,
        rydshift_tool::apple(property = "autocorrectionDisabled", module = "SwiftUI")
    )]
    pub fn autocorrection_disabled(&self) -> bool {
        match self.absent {}
    }

    /// Sets `SwiftUICore.EnvironmentValues.autocorrectionDisabled`.
    #[cfg_attr(
        rydshift,
        rydshift_tool::apple(property = "autocorrectionDisabled", set, module = "SwiftUI")
    )]
    pub fn set_autocorrection_disabled(&mut self, value: bool) {
        let _ = value;
        match self.absent {}
    }

    /// `SwiftUICore.EnvironmentValues.toolbarLabelStyle`.
    #[cfg_attr(
        rydshift,
        rydshift_tool::apple(property = "toolbarLabelStyle", module = "SwiftUI")
    )]
    pub fn toolbar_label_style(&self) -> Option<ToolbarLabelStyle> {
        match self.absent {}
    }

    /// `SwiftUICore.EnvironmentValues.buttonRepeatBehavior`.
    #[cfg_attr(
        rydshift,
        rydshift_tool::apple(property = "buttonRepeatBehavior", module = "SwiftUI")
    )]
    pub fn button_repeat_behavior(&self) -> ButtonRepeatBehavior {
        match self.absent {}
    }

    /// `SwiftUICore.EnvironmentValues.isFocusEffectEnabled`.
    #[cfg_attr(
        rydshift,
        rydshift_tool::apple(property = "isFocusEffectEnabled", module = "SwiftUI")
    )]
    pub fn is_focus_effect_enabled(&self) -> bool {
        match self.absent {}
    }

    /// Sets `SwiftUICore.EnvironmentValues.isFocusEffectEnabled`.
    #[cfg_attr(
        rydshift,
        rydshift_tool::apple(property = "isFocusEffectEnabled", set, module = "SwiftUI")
    )]
    pub fn set_is_focus_effect_enabled(&mut self, value: bool) {
        let _ = value;
        match self.absent {}
    }

    /// `SwiftUICore.EnvironmentValues.isFocused`.
    #[cfg_attr(
        rydshift,
        rydshift_tool::apple(property = "isFocused", module = "SwiftUI")
    )]
    pub fn is_focused(&self) -> bool {
        match self.absent {}
    }
}

impl EnvironmentValues {
    /// `SwiftUICore.EnvironmentValues.labelsVisibility`.
    #[cfg_attr(
        rydshift,
        rydshift_tool::apple(property = "labelsVisibility", module = "SwiftUI")
    )]
    pub fn labels_visibility(&self) -> Visibility {
        match self.absent {}
    }

    /// Sets `SwiftUICore.EnvironmentValues.labelsVisibility`.
    #[cfg_attr(
        rydshift,
        rydshift_tool::apple(property = "labelsVisibility", set, module = "SwiftUI")
    )]
    pub fn set_labels_visibility(&mut self, value: Visibility) {
        let _ = value;
        match self.absent {}
    }

    /// `SwiftUICore.EnvironmentValues.dismissWindow`.
    #[cfg_attr(
        rydshift,
        rydshift_tool::apple(property = "dismissWindow", module = "SwiftUI")
    )]
    pub fn dismiss_window(&self) -> DismissWindowAction {
        match self.absent {}
    }

    /// `SwiftUICore.EnvironmentValues.rename`.
    #[cfg_attr(
        rydshift,
        rydshift_tool::apple(property = "rename", module = "SwiftUI")
    )]
    pub fn rename(&self) -> Option<RenameAction> {
        match self.absent {}
    }

    /// `SwiftUICore.EnvironmentValues.badgeProminence`.
    #[cfg_attr(
        rydshift,
        rydshift_tool::apple(property = "badgeProminence", module = "SwiftUI")
    )]
    pub fn badge_prominence(&self) -> BadgeProminence {
        match self.absent {}
    }

    /// Sets `SwiftUICore.EnvironmentValues.badgeProminence`.
    #[cfg_attr(
        rydshift,
        rydshift_tool::apple(property = "badgeProminence", set, module = "SwiftUI")
    )]
    pub fn set_badge_prominence(&mut self, value: &BadgeProminence) {
        let _ = value;
        match self.absent {}
    }

    /// `SwiftUICore.EnvironmentValues.layoutDirection`.
    #[cfg_attr(rydshift, rydshift_tool::apple(property = "layoutDirection"))]
    pub fn layout_direction(&self) -> LayoutDirection {
        match self.absent {}
    }

    /// Sets `SwiftUICore.EnvironmentValues.layoutDirection`.
    #[cfg_attr(rydshift, rydshift_tool::apple(property = "layoutDirection", set))]
    pub fn set_layout_direction(&mut self, value: LayoutDirection) {
        let _ = value;
        match self.absent {}
    }

    /// `SwiftUICore.EnvironmentValues.isEnabled`.
    #[cfg_attr(rydshift, rydshift_tool::apple(property = "isEnabled"))]
    pub fn is_enabled(&self) -> bool {
        match self.absent {}
    }

    /// Sets `SwiftUICore.EnvironmentValues.isEnabled`.
    #[cfg_attr(rydshift, rydshift_tool::apple(property = "isEnabled", set))]
    pub fn set_is_enabled(&mut self, value: bool) {
        let _ = value;
        match self.absent {}
    }
}
