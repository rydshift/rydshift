// SwiftUI, the interface of every platform: SwiftUICore's views and SwiftUI's.
//
// Written by `tooling/apple/` from the symbol graphs of Xcode build 17F42's SDKs:
// `pixi run generate:apple` writes it again; never edit it.

impl EnvironmentValues {
    /// `SwiftUICore.EnvironmentValues.scrollDismissesKeyboardMode`.
    #[cfg_attr(
        rydshift,
        rydshift_tool::apple(property = "scrollDismissesKeyboardMode", module = "SwiftUI")
    )]
    pub fn scroll_dismisses_keyboard_mode(&self) -> ScrollDismissesKeyboardMode {
        match self.absent {}
    }

    /// Sets `SwiftUICore.EnvironmentValues.scrollDismissesKeyboardMode`.
    #[cfg_attr(
        rydshift,
        rydshift_tool::apple(property = "scrollDismissesKeyboardMode", set, module = "SwiftUI")
    )]
    pub fn set_scroll_dismisses_keyboard_mode(&mut self, value: &ScrollDismissesKeyboardMode) {
        let _ = value;
        match self.absent {}
    }

    /// `SwiftUICore.EnvironmentValues.verticalScrollBounceBehavior`.
    #[cfg_attr(
        rydshift,
        rydshift_tool::apple(property = "verticalScrollBounceBehavior", module = "SwiftUI")
    )]
    pub fn vertical_scroll_bounce_behavior(&self) -> ScrollBounceBehavior {
        match self.absent {}
    }

    /// Sets `SwiftUICore.EnvironmentValues.verticalScrollBounceBehavior`.
    #[cfg_attr(
        rydshift,
        rydshift_tool::apple(property = "verticalScrollBounceBehavior", set, module = "SwiftUI")
    )]
    pub fn set_vertical_scroll_bounce_behavior(&mut self, value: &ScrollBounceBehavior) {
        let _ = value;
        match self.absent {}
    }

    /// `SwiftUICore.EnvironmentValues.horizontalScrollBounceBehavior`.
    #[cfg_attr(
        rydshift,
        rydshift_tool::apple(property = "horizontalScrollBounceBehavior", module = "SwiftUI")
    )]
    pub fn horizontal_scroll_bounce_behavior(&self) -> ScrollBounceBehavior {
        match self.absent {}
    }

    /// Sets `SwiftUICore.EnvironmentValues.horizontalScrollBounceBehavior`.
    #[cfg_attr(
        rydshift,
        rydshift_tool::apple(property = "horizontalScrollBounceBehavior", set, module = "SwiftUI")
    )]
    pub fn set_horizontal_scroll_bounce_behavior(&mut self, value: &ScrollBounceBehavior) {
        let _ = value;
        match self.absent {}
    }

    /// `SwiftUICore.EnvironmentValues.isSearching`.
    #[cfg_attr(
        rydshift,
        rydshift_tool::apple(property = "isSearching", module = "SwiftUI")
    )]
    pub fn is_searching(&self) -> bool {
        match self.absent {}
    }

    /// `SwiftUICore.EnvironmentValues.dismissSearch`.
    #[cfg_attr(
        rydshift,
        rydshift_tool::apple(property = "dismissSearch", module = "SwiftUI")
    )]
    pub fn dismiss_search(&self) -> DismissSearchAction {
        match self.absent {}
    }

    /// `SwiftUICore.EnvironmentValues.searchSuggestionsPlacement`.
    #[cfg_attr(
        rydshift,
        rydshift_tool::apple(property = "searchSuggestionsPlacement", module = "SwiftUI")
    )]
    pub fn search_suggestions_placement(&self) -> SearchSuggestionsPlacement {
        match self.absent {}
    }

    /// `SwiftUICore.EnvironmentValues.documentConfiguration`.
    #[cfg_attr(
        rydshift,
        rydshift_tool::apple(property = "documentConfiguration", module = "SwiftUI")
    )]
    pub fn document_configuration(&self) -> Option<DocumentConfiguration> {
        match self.absent {}
    }
}

impl EnvironmentValues {
    /// `SwiftUICore.EnvironmentValues.undoManager`.
    #[cfg_attr(
        rydshift,
        rydshift_tool::apple(property = "undoManager", module = "SwiftUI")
    )]
    pub fn undo_manager(&self) -> Option<UndoManager> {
        match self.absent {}
    }

    /// `SwiftUICore.EnvironmentValues.openSettings`.
    #[cfg_attr(
        rydshift,
        rydshift_tool::apple(
            property = "openSettings",
            available = "macOS 15.0",
            module = "SwiftUI"
        )
    )]
    pub fn open_settings(&self) -> OpenSettingsAction {
        match self.absent {}
    }

    /// `SwiftUICore.EnvironmentValues.resetFocus`.
    #[cfg_attr(
        rydshift,
        rydshift_tool::apple(
            property = "resetFocus",
            available = "macOS 15.0",
            module = "SwiftUI"
        )
    )]
    pub fn reset_focus(&self) -> ResetFocusAction {
        match self.absent {}
    }

    /// `SwiftUICore.EnvironmentValues.preferredPencilDoubleTapAction`.
    #[cfg_attr(
        rydshift,
        rydshift_tool::apple(property = "preferredPencilDoubleTapAction", module = "SwiftUI")
    )]
    pub fn preferred_pencil_double_tap_action(&self) -> PencilPreferredAction {
        match self.absent {}
    }

    /// `SwiftUICore.EnvironmentValues.preferredPencilSqueezeAction`.
    #[cfg_attr(
        rydshift,
        rydshift_tool::apple(property = "preferredPencilSqueezeAction", module = "SwiftUI")
    )]
    pub fn preferred_pencil_squeeze_action(&self) -> PencilPreferredAction {
        match self.absent {}
    }

    /// `SwiftUICore.EnvironmentValues.isUserAuthenticationEnabled`.
    #[cfg_attr(
        rydshift,
        rydshift_tool::apple(property = "isUserAuthenticationEnabled", module = "SwiftUI")
    )]
    pub fn is_user_authentication_enabled(&self) -> bool {
        match self.absent {}
    }

    /// `SwiftUICore.EnvironmentValues.accessibilityQuickActionsEnabled`.
    #[cfg_attr(
        rydshift,
        rydshift_tool::apple(property = "accessibilityQuickActionsEnabled", module = "SwiftUI")
    )]
    pub fn accessibility_quick_actions_enabled(&self) -> bool {
        match self.absent {}
    }

    /// `SwiftUICore.EnvironmentValues.supportsRemoteScenes`.
    #[cfg_attr(
        rydshift,
        rydshift_tool::apple(
            property = "supportsRemoteScenes",
            available = "macOS 26.0, iOS 26.0, macCatalyst 26.0",
            module = "SwiftUI"
        )
    )]
    pub fn supports_remote_scenes(&self, since: Since26_0) -> bool {
        let _ = since;
        match self.absent {}
    }

    /// `SwiftUICore.EnvironmentValues.textSelectionAffinity`.
    #[cfg_attr(
        rydshift,
        rydshift_tool::apple(property = "textSelectionAffinity", module = "SwiftUI")
    )]
    pub fn text_selection_affinity(&self) -> TextSelectionAffinity {
        match self.absent {}
    }

    /// Sets `SwiftUICore.EnvironmentValues.textSelectionAffinity`.
    #[cfg_attr(
        rydshift,
        rydshift_tool::apple(property = "textSelectionAffinity", set, module = "SwiftUI")
    )]
    pub fn set_text_selection_affinity(&mut self, value: TextSelectionAffinity) {
        let _ = value;
        match self.absent {}
    }
}
