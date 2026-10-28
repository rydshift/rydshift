// UIKit, the interface of iOS and Mac Catalyst.
//
// Written by `tooling/apple/` from the symbol graphs of Xcode build 17F42's SDKs:
// `pixi run generate:apple` writes it again; never edit it.

impl UiResponder {
    /// `UIKit.UIResponder.keyboardWillShowNotification`.
    #[cfg_attr(
        rydshift,
        rydshift_tool::apple(static_property = "keyboardWillShowNotification")
    )]
    pub fn keyboard_will_show_notification(main: MainThread) -> NsNotificationName {
        main.never()
    }

    /// `UIKit.UIResponder.keyboardDidShowNotification`.
    #[cfg_attr(
        rydshift,
        rydshift_tool::apple(static_property = "keyboardDidShowNotification")
    )]
    pub fn keyboard_did_show_notification(main: MainThread) -> NsNotificationName {
        main.never()
    }

    /// `UIKit.UIResponder.keyboardWillHideNotification`.
    #[cfg_attr(
        rydshift,
        rydshift_tool::apple(static_property = "keyboardWillHideNotification")
    )]
    pub fn keyboard_will_hide_notification(main: MainThread) -> NsNotificationName {
        main.never()
    }

    /// `UIKit.UIResponder.keyboardDidHideNotification`.
    #[cfg_attr(
        rydshift,
        rydshift_tool::apple(static_property = "keyboardDidHideNotification")
    )]
    pub fn keyboard_did_hide_notification(main: MainThread) -> NsNotificationName {
        main.never()
    }

    /// `UIKit.UIResponder.keyboardFrameBeginUserInfoKey`.
    #[cfg_attr(
        rydshift,
        rydshift_tool::apple(static_property = "keyboardFrameBeginUserInfoKey")
    )]
    pub fn keyboard_frame_begin_user_info_key(main: MainThread) -> String {
        main.never()
    }

    /// `UIKit.UIResponder.keyboardFrameEndUserInfoKey`.
    #[cfg_attr(
        rydshift,
        rydshift_tool::apple(static_property = "keyboardFrameEndUserInfoKey")
    )]
    pub fn keyboard_frame_end_user_info_key(main: MainThread) -> String {
        main.never()
    }

    /// `UIKit.UIResponder.keyboardAnimationDurationUserInfoKey`.
    #[cfg_attr(
        rydshift,
        rydshift_tool::apple(static_property = "keyboardAnimationDurationUserInfoKey")
    )]
    pub fn keyboard_animation_duration_user_info_key(main: MainThread) -> String {
        main.never()
    }

    /// `UIKit.UIResponder.keyboardAnimationCurveUserInfoKey`.
    #[cfg_attr(
        rydshift,
        rydshift_tool::apple(static_property = "keyboardAnimationCurveUserInfoKey")
    )]
    pub fn keyboard_animation_curve_user_info_key(main: MainThread) -> String {
        main.never()
    }

    /// `UIKit.UIResponder.keyboardIsLocalUserInfoKey`.
    #[cfg_attr(
        rydshift,
        rydshift_tool::apple(static_property = "keyboardIsLocalUserInfoKey")
    )]
    pub fn keyboard_is_local_user_info_key(main: MainThread) -> String {
        main.never()
    }

    /// `UIKit.UIResponder.keyboardWillChangeFrameNotification`.
    #[cfg_attr(
        rydshift,
        rydshift_tool::apple(static_property = "keyboardWillChangeFrameNotification")
    )]
    pub fn keyboard_will_change_frame_notification(main: MainThread) -> NsNotificationName {
        main.never()
    }
}

impl UiResponder {
    /// `UIKit.UIResponder.keyboardDidChangeFrameNotification`.
    #[cfg_attr(
        rydshift,
        rydshift_tool::apple(static_property = "keyboardDidChangeFrameNotification")
    )]
    pub fn keyboard_did_change_frame_notification(main: MainThread) -> NsNotificationName {
        main.never()
    }

    /// `UIKit.UIResponder.next`.
    #[cfg_attr(rydshift, rydshift_tool::apple(property = "next"))]
    pub fn next_(&self) -> Option<UiResponder> {
        match self.absent {}
    }

    /// `UIKit.UIResponder.canBecomeFirstResponder`.
    #[cfg_attr(rydshift, rydshift_tool::apple(property = "canBecomeFirstResponder"))]
    pub fn can_become_first_responder(&self) -> bool {
        match self.absent {}
    }

    /// `UIKit.UIResponder.becomeFirstResponder()`.
    #[cfg_attr(rydshift, rydshift_tool::apple(method = "becomeFirstResponder()"))]
    pub fn become_first_responder(&self) -> bool {
        match self.absent {}
    }

    /// `UIKit.UIResponder.canResignFirstResponder`.
    #[cfg_attr(rydshift, rydshift_tool::apple(property = "canResignFirstResponder"))]
    pub fn can_resign_first_responder(&self) -> bool {
        match self.absent {}
    }

    /// `UIKit.UIResponder.resignFirstResponder()`.
    #[cfg_attr(rydshift, rydshift_tool::apple(method = "resignFirstResponder()"))]
    pub fn resign_first_responder(&self) -> bool {
        match self.absent {}
    }

    /// `UIKit.UIResponder.isFirstResponder`.
    #[cfg_attr(rydshift, rydshift_tool::apple(property = "isFirstResponder"))]
    pub fn is_first_responder(&self) -> bool {
        match self.absent {}
    }

    /// `UIKit.UIResponder.motionBegan(_:with:)`.
    #[cfg_attr(rydshift, rydshift_tool::apple(method = "motionBegan(_:with:)"))]
    pub fn motion_began(&self, motion: UiEventEventSubtype, event: Option<&UiEvent>) {
        let _ = (motion, event);
        match self.absent {}
    }

    /// `UIKit.UIResponder.motionEnded(_:with:)`.
    #[cfg_attr(rydshift, rydshift_tool::apple(method = "motionEnded(_:with:)"))]
    pub fn motion_ended(&self, motion: UiEventEventSubtype, event: Option<&UiEvent>) {
        let _ = (motion, event);
        match self.absent {}
    }

    /// `UIKit.UIResponder.motionCancelled(_:with:)`.
    #[cfg_attr(rydshift, rydshift_tool::apple(method = "motionCancelled(_:with:)"))]
    pub fn motion_cancelled(&self, motion: UiEventEventSubtype, event: Option<&UiEvent>) {
        let _ = (motion, event);
        match self.absent {}
    }
}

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

    /// `UIKit.UIResponder.inputAccessoryViewController`.
    #[cfg_attr(
        rydshift,
        rydshift_tool::apple(property = "inputAccessoryViewController")
    )]
    pub fn input_accessory_view_controller(&self) -> Option<UiInputViewController> {
        match self.absent {}
    }
}
