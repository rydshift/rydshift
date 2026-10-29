// SwiftUI, the interface of every platform: SwiftUICore's views and SwiftUI's.
//
// Written by `tooling/apple/` from the symbol graphs of Xcode build 17F42's SDKs:
// `pixi run generate:apple` writes it again; never edit it.

impl EnvironmentValues {
    /// `SwiftUI.EnvironmentValues.undoManager`.
    #[cfg_attr(rydshift, rydshift_tool::apple(property = "undoManager"))]
    pub fn undo_manager(&self) -> Option<UndoManager> {
        match self.absent {}
    }

    /// `SwiftUI.EnvironmentValues.openSettings`.
    #[cfg_attr(
        rydshift,
        rydshift_tool::apple(property = "openSettings", available = "macOS 15.0")
    )]
    pub fn open_settings(&self) -> OpenSettingsAction {
        match self.absent {}
    }

    /// `SwiftUI.EnvironmentValues.resetFocus`.
    #[cfg_attr(
        rydshift,
        rydshift_tool::apple(property = "resetFocus", available = "macOS 15.0")
    )]
    pub fn reset_focus(&self) -> ResetFocusAction {
        match self.absent {}
    }

    /// `SwiftUI.EnvironmentValues.preferredPencilDoubleTapAction`.
    #[cfg_attr(
        rydshift,
        rydshift_tool::apple(property = "preferredPencilDoubleTapAction")
    )]
    pub fn preferred_pencil_double_tap_action(&self) -> PencilPreferredAction {
        match self.absent {}
    }

    /// `SwiftUI.EnvironmentValues.preferredPencilSqueezeAction`.
    #[cfg_attr(
        rydshift,
        rydshift_tool::apple(property = "preferredPencilSqueezeAction")
    )]
    pub fn preferred_pencil_squeeze_action(&self) -> PencilPreferredAction {
        match self.absent {}
    }

    /// `SwiftUI.EnvironmentValues.isUserAuthenticationEnabled`.
    #[cfg_attr(
        rydshift,
        rydshift_tool::apple(property = "isUserAuthenticationEnabled")
    )]
    pub fn is_user_authentication_enabled(&self) -> bool {
        match self.absent {}
    }

    /// `SwiftUI.EnvironmentValues.accessibilityQuickActionsEnabled`.
    #[cfg_attr(
        rydshift,
        rydshift_tool::apple(property = "accessibilityQuickActionsEnabled")
    )]
    pub fn accessibility_quick_actions_enabled(&self) -> bool {
        match self.absent {}
    }

    /// `SwiftUI.EnvironmentValues.supportsRemoteScenes`.
    #[cfg_attr(
        rydshift,
        rydshift_tool::apple(
            property = "supportsRemoteScenes",
            available = "macOS 26.0, iOS 26.0, macCatalyst 26.0"
        )
    )]
    pub fn supports_remote_scenes(&self, since: Since26_0) -> bool {
        let _ = since;
        match self.absent {}
    }

    /// `SwiftUI.EnvironmentValues.textSelectionAffinity`.
    #[cfg_attr(rydshift, rydshift_tool::apple(property = "textSelectionAffinity"))]
    pub fn text_selection_affinity(&self) -> TextSelectionAffinity {
        match self.absent {}
    }

    /// Sets `SwiftUI.EnvironmentValues.textSelectionAffinity`.
    #[cfg_attr(
        rydshift,
        rydshift_tool::apple(property = "textSelectionAffinity", set)
    )]
    pub fn set_text_selection_affinity(&mut self, value: TextSelectionAffinity) {
        let _ = value;
        match self.absent {}
    }
}

impl EnvironmentValues {
    /// `SwiftUI.EnvironmentValues.menuIndicatorVisibility`.
    #[cfg_attr(rydshift, rydshift_tool::apple(property = "menuIndicatorVisibility"))]
    pub fn menu_indicator_visibility(&self) -> Visibility {
        match self.absent {}
    }

    /// Sets `SwiftUI.EnvironmentValues.menuIndicatorVisibility`.
    #[cfg_attr(
        rydshift,
        rydshift_tool::apple(property = "menuIndicatorVisibility", set)
    )]
    pub fn set_menu_indicator_visibility(&mut self, value: Visibility) {
        let _ = value;
        match self.absent {}
    }

    /// `SwiftUI.EnvironmentValues.keyboardShortcut`.
    #[cfg_attr(rydshift, rydshift_tool::apple(property = "keyboardShortcut"))]
    pub fn keyboard_shortcut(&self) -> Option<KeyboardShortcut> {
        match self.absent {}
    }

    /// `SwiftUI.EnvironmentValues.autocorrectionDisabled`.
    #[cfg_attr(rydshift, rydshift_tool::apple(property = "autocorrectionDisabled"))]
    pub fn autocorrection_disabled(&self) -> bool {
        match self.absent {}
    }

    /// Sets `SwiftUI.EnvironmentValues.autocorrectionDisabled`.
    #[cfg_attr(
        rydshift,
        rydshift_tool::apple(property = "autocorrectionDisabled", set)
    )]
    pub fn set_autocorrection_disabled(&mut self, value: bool) {
        let _ = value;
        match self.absent {}
    }

    /// `SwiftUI.EnvironmentValues.toolbarLabelStyle`.
    #[cfg_attr(rydshift, rydshift_tool::apple(property = "toolbarLabelStyle"))]
    pub fn toolbar_label_style(&self) -> Option<ToolbarLabelStyle> {
        match self.absent {}
    }

    /// `SwiftUI.EnvironmentValues.buttonRepeatBehavior`.
    #[cfg_attr(rydshift, rydshift_tool::apple(property = "buttonRepeatBehavior"))]
    pub fn button_repeat_behavior(&self) -> ButtonRepeatBehavior {
        match self.absent {}
    }

    /// `SwiftUI.EnvironmentValues.isFocusEffectEnabled`.
    #[cfg_attr(rydshift, rydshift_tool::apple(property = "isFocusEffectEnabled"))]
    pub fn is_focus_effect_enabled(&self) -> bool {
        match self.absent {}
    }

    /// Sets `SwiftUI.EnvironmentValues.isFocusEffectEnabled`.
    #[cfg_attr(rydshift, rydshift_tool::apple(property = "isFocusEffectEnabled", set))]
    pub fn set_is_focus_effect_enabled(&mut self, value: bool) {
        let _ = value;
        match self.absent {}
    }

    /// `SwiftUI.EnvironmentValues.isFocused`.
    #[cfg_attr(rydshift, rydshift_tool::apple(property = "isFocused"))]
    pub fn is_focused(&self) -> bool {
        match self.absent {}
    }
}

impl EnvironmentValues {
    /// `SwiftUI.EnvironmentValues.labelsVisibility`.
    #[cfg_attr(rydshift, rydshift_tool::apple(property = "labelsVisibility"))]
    pub fn labels_visibility(&self) -> Visibility {
        match self.absent {}
    }

    /// Sets `SwiftUI.EnvironmentValues.labelsVisibility`.
    #[cfg_attr(rydshift, rydshift_tool::apple(property = "labelsVisibility", set))]
    pub fn set_labels_visibility(&mut self, value: Visibility) {
        let _ = value;
        match self.absent {}
    }

    /// `SwiftUI.EnvironmentValues.dismissWindow`.
    #[cfg_attr(rydshift, rydshift_tool::apple(property = "dismissWindow"))]
    pub fn dismiss_window(&self) -> DismissWindowAction {
        match self.absent {}
    }

    /// `SwiftUI.EnvironmentValues.rename`.
    #[cfg_attr(rydshift, rydshift_tool::apple(property = "rename"))]
    pub fn rename(&self) -> Option<RenameAction> {
        match self.absent {}
    }

    /// `SwiftUI.EnvironmentValues.badgeProminence`.
    #[cfg_attr(rydshift, rydshift_tool::apple(property = "badgeProminence"))]
    pub fn badge_prominence(&self) -> BadgeProminence {
        match self.absent {}
    }

    /// Sets `SwiftUI.EnvironmentValues.badgeProminence`.
    #[cfg_attr(rydshift, rydshift_tool::apple(property = "badgeProminence", set))]
    pub fn set_badge_prominence(&mut self, value: &BadgeProminence) {
        let _ = value;
        match self.absent {}
    }

    /// `SwiftUI.EnvironmentValues.layoutDirection`.
    #[cfg_attr(rydshift, rydshift_tool::apple(property = "layoutDirection"))]
    pub fn layout_direction(&self) -> LayoutDirection {
        match self.absent {}
    }

    /// Sets `SwiftUI.EnvironmentValues.layoutDirection`.
    #[cfg_attr(rydshift, rydshift_tool::apple(property = "layoutDirection", set))]
    pub fn set_layout_direction(&mut self, value: LayoutDirection) {
        let _ = value;
        match self.absent {}
    }

    /// `SwiftUI.EnvironmentValues.isEnabled`.
    #[cfg_attr(rydshift, rydshift_tool::apple(property = "isEnabled"))]
    pub fn is_enabled(&self) -> bool {
        match self.absent {}
    }

    /// Sets `SwiftUI.EnvironmentValues.isEnabled`.
    #[cfg_attr(rydshift, rydshift_tool::apple(property = "isEnabled", set))]
    pub fn set_is_enabled(&mut self, value: bool) {
        let _ = value;
        match self.absent {}
    }
}
