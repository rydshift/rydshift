// UIKit, the interface of iOS and Mac Catalyst.
//
// Written by `tooling/apple/` from the symbol graphs of Xcode build 17F42's SDKs:
// `pixi run generate:apple` writes it again; never edit it.

impl UiResponder {
    /// `UIKit.UIResponder.remoteControlReceived(with:)`.
    #[cfg_attr(
        rydshift,
        rydshift_tool::apple(method = "remoteControlReceived(with:)")
    )]
    pub fn remote_control_received(&self, event: Option<&UiEvent>) {
        let _ = event;
        match self.absent {}
    }

    /// `UIKit.UIResponder.buildMenu(with:)`.
    #[cfg_attr(rydshift, rydshift_tool::apple(method = "buildMenu(with:)"))]
    pub fn build_menu(&self, builder: &AnyUiMenuBuilder) {
        let _ = builder;
        match self.absent {}
    }

    /// `UIKit.UIResponder.validate(_:)`.
    #[cfg_attr(rydshift, rydshift_tool::apple(method = "validate(_:)"))]
    pub fn validate(&self, command: &UiCommand) {
        let _ = command;
        match self.absent {}
    }

    /// `UIKit.UIResponder.undoManager`.
    #[cfg_attr(rydshift, rydshift_tool::apple(property = "undoManager"))]
    pub fn undo_manager(&self) -> Option<UndoManager> {
        match self.absent {}
    }

    /// `UIKit.UIResponder.editingInteractionConfiguration`.
    #[cfg_attr(
        rydshift,
        rydshift_tool::apple(property = "editingInteractionConfiguration")
    )]
    pub fn editing_interaction_configuration(&self) -> UiEditingInteractionConfiguration {
        match self.absent {}
    }

    /// `UIKit.UIResponder.keyCommands`.
    #[cfg_attr(rydshift, rydshift_tool::apple(property = "keyCommands"))]
    pub fn key_commands(&self) -> Option<Vec<UiKeyCommand>> {
        match self.absent {}
    }

    /// `UIKit.UIResponder.inputView`.
    #[cfg_attr(rydshift, rydshift_tool::apple(property = "inputView"))]
    pub fn input_view(&self) -> Option<UiView> {
        match self.absent {}
    }

    /// `UIKit.UIResponder.inputAccessoryView`.
    #[cfg_attr(rydshift, rydshift_tool::apple(property = "inputAccessoryView"))]
    pub fn input_accessory_view(&self) -> Option<UiView> {
        match self.absent {}
    }

    /// `UIKit.UIResponder.inputAssistantItem`.
    #[cfg_attr(rydshift, rydshift_tool::apple(property = "inputAssistantItem"))]
    pub fn input_assistant_item(&self) -> UiTextInputAssistantItem {
        match self.absent {}
    }

    /// `UIKit.UIResponder.inputViewController`.
    #[cfg_attr(rydshift, rydshift_tool::apple(property = "inputViewController"))]
    pub fn input_view_controller(&self) -> Option<UiInputViewController> {
        match self.absent {}
    }
}

impl UiResponder {
    /// `UIKit.UIResponder.inputAccessoryViewController`.
    #[cfg_attr(
        rydshift,
        rydshift_tool::apple(property = "inputAccessoryViewController")
    )]
    pub fn input_accessory_view_controller(&self) -> Option<UiInputViewController> {
        match self.absent {}
    }

    /// `UIKit.UIResponder.textInputMode`.
    #[cfg_attr(rydshift, rydshift_tool::apple(property = "textInputMode"))]
    pub fn text_input_mode(&self) -> Option<UiTextInputMode> {
        match self.absent {}
    }

    /// `UIKit.UIResponder.textInputContextIdentifier`.
    #[cfg_attr(
        rydshift,
        rydshift_tool::apple(property = "textInputContextIdentifier")
    )]
    pub fn text_input_context_identifier(&self) -> Option<String> {
        match self.absent {}
    }

    /// `UIKit.UIResponder.clearTextInputContextIdentifier(_:)`.
    #[cfg_attr(
        rydshift,
        rydshift_tool::apple(static_method = "clearTextInputContextIdentifier(_:)")
    )]
    pub fn clear_text_input_context_identifier(main: MainThread, identifier: &str) {
        let _ = identifier;
        main.never()
    }

    /// `UIKit.UIResponder.reloadInputViews()`.
    #[cfg_attr(rydshift, rydshift_tool::apple(method = "reloadInputViews()"))]
    pub fn reload_input_views(&self) {
        match self.absent {}
    }

    /// `UIKit.UIResponder.userActivity`.
    #[cfg_attr(rydshift, rydshift_tool::apple(property = "userActivity"))]
    pub fn user_activity(&self) -> Option<NsUserActivity> {
        match self.absent {}
    }

    /// Sets `UIKit.UIResponder.userActivity`.
    #[cfg_attr(rydshift, rydshift_tool::apple(property = "userActivity", set))]
    pub fn set_user_activity(&self, value: Option<&NsUserActivity>) {
        let _ = value;
        match self.absent {}
    }

    /// `UIKit.UIResponder.updateUserActivityState(_:)`.
    #[cfg_attr(rydshift, rydshift_tool::apple(method = "updateUserActivityState(_:)"))]
    pub fn update_user_activity_state(&self, activity: &NsUserActivity) {
        let _ = activity;
        match self.absent {}
    }

    /// `UIKit.UIResponder.restoreUserActivityState(_:)`.
    #[cfg_attr(
        rydshift,
        rydshift_tool::apple(method = "restoreUserActivityState(_:)")
    )]
    pub fn restore_user_activity_state(&self, activity: &NsUserActivity) {
        let _ = activity;
        match self.absent {}
    }

    /// `UIKit.UIResponder.captureTextFromCamera(_:)`.
    #[cfg_attr(rydshift, rydshift_tool::apple(method = "captureTextFromCamera(_:)"))]
    pub fn capture_text_from_camera(&self, sender: Option<&NsObject>) {
        let _ = sender;
        match self.absent {}
    }
}

impl UiResponder {
    /// `UIKit.UIResponder.activityItemsConfiguration`.
    #[cfg_attr(
        rydshift,
        rydshift_tool::apple(property = "activityItemsConfiguration")
    )]
    pub fn activity_items_configuration(&self) -> Option<AnyUiActivityItemsConfigurationReading> {
        match self.absent {}
    }

    /// Sets `UIKit.UIResponder.activityItemsConfiguration`.
    #[cfg_attr(
        rydshift,
        rydshift_tool::apple(property = "activityItemsConfiguration", set)
    )]
    pub fn set_activity_items_configuration(
        &self,
        value: Option<&AnyUiActivityItemsConfigurationReading>,
    ) {
        let _ = value;
        match self.absent {}
    }

    /// `UIKit.UIResponder.init()`.
    #[cfg_attr(rydshift, rydshift_tool::apple(init = "init()"))]
    pub fn new(main: MainThread) -> UiResponder {
        main.never()
    }

    /// `UIKit.UIResponder.pasteConfiguration`.
    #[cfg_attr(rydshift, rydshift_tool::apple(property = "pasteConfiguration"))]
    pub fn paste_configuration(&self) -> Option<UiPasteConfiguration> {
        match self.absent {}
    }

    /// Sets `UIKit.UIResponder.pasteConfiguration`.
    #[cfg_attr(rydshift, rydshift_tool::apple(property = "pasteConfiguration", set))]
    pub fn set_paste_configuration(&self, value: Option<&UiPasteConfiguration>) {
        let _ = value;
        match self.absent {}
    }

    /// `UIKit.UIResponder.paste(itemProviders:)`.
    #[cfg_attr(rydshift, rydshift_tool::apple(method = "paste(itemProviders:)"))]
    pub fn paste_item_providers(&self, item_providers: &[&NsItemProvider]) {
        let _ = item_providers;
        match self.absent {}
    }

    /// `UIKit.UIResponder.canPaste(_:)`.
    #[cfg_attr(rydshift, rydshift_tool::apple(method = "canPaste(_:)"))]
    pub fn can_paste(&self, item_providers: &[&NsItemProvider]) -> bool {
        let _ = item_providers;
        match self.absent {}
    }

    /// `UIKit.UIResponder.cut(_:)`.
    #[cfg_attr(rydshift, rydshift_tool::apple(method = "cut(_:)"))]
    pub fn cut(&self, sender: Option<&NsObject>) {
        let _ = sender;
        match self.absent {}
    }

    /// `UIKit.UIResponder.copy(_:)`.
    #[cfg_attr(rydshift, rydshift_tool::apple(method = "copy(_:)"))]
    pub fn copy(&self, sender: Option<&NsObject>) {
        let _ = sender;
        match self.absent {}
    }

    /// `UIKit.UIResponder.paste(_:)`.
    #[cfg_attr(rydshift, rydshift_tool::apple(method = "paste(_:)"))]
    pub fn paste(&self, sender: Option<&NsObject>) {
        let _ = sender;
        match self.absent {}
    }
}
