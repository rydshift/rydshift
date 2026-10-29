// UIKit, the interface of iOS and Mac Catalyst.
//
// Written by `tooling/apple/` from the symbol graphs of Xcode build 17F42's SDKs:
// `pixi run generate:apple` writes it again; never edit it.

impl UiResponder {
    /// `UIKit.UIResponder.keyboardWillShowNotification`.
    #[cfg_attr(
        rydshift,
        rydshift_tool::apple(static_property = "keyboardWillShowNotification", nonisolated)
    )]
    pub fn keyboard_will_show_notification(platform: Platform) -> NsNotificationName {
        platform.never()
    }

    /// `UIKit.UIResponder.keyboardDidShowNotification`.
    #[cfg_attr(
        rydshift,
        rydshift_tool::apple(static_property = "keyboardDidShowNotification", nonisolated)
    )]
    pub fn keyboard_did_show_notification(platform: Platform) -> NsNotificationName {
        platform.never()
    }

    /// `UIKit.UIResponder.keyboardWillHideNotification`.
    #[cfg_attr(
        rydshift,
        rydshift_tool::apple(static_property = "keyboardWillHideNotification", nonisolated)
    )]
    pub fn keyboard_will_hide_notification(platform: Platform) -> NsNotificationName {
        platform.never()
    }

    /// `UIKit.UIResponder.keyboardDidHideNotification`.
    #[cfg_attr(
        rydshift,
        rydshift_tool::apple(static_property = "keyboardDidHideNotification", nonisolated)
    )]
    pub fn keyboard_did_hide_notification(platform: Platform) -> NsNotificationName {
        platform.never()
    }

    /// `UIKit.UIResponder.keyboardFrameBeginUserInfoKey`.
    #[cfg_attr(
        rydshift,
        rydshift_tool::apple(static_property = "keyboardFrameBeginUserInfoKey", nonisolated)
    )]
    pub fn keyboard_frame_begin_user_info_key(platform: Platform) -> String {
        platform.never()
    }

    /// `UIKit.UIResponder.keyboardFrameEndUserInfoKey`.
    #[cfg_attr(
        rydshift,
        rydshift_tool::apple(static_property = "keyboardFrameEndUserInfoKey", nonisolated)
    )]
    pub fn keyboard_frame_end_user_info_key(platform: Platform) -> String {
        platform.never()
    }

    /// `UIKit.UIResponder.keyboardAnimationDurationUserInfoKey`.
    #[cfg_attr(
        rydshift,
        rydshift_tool::apple(
            static_property = "keyboardAnimationDurationUserInfoKey",
            nonisolated
        )
    )]
    pub fn keyboard_animation_duration_user_info_key(platform: Platform) -> String {
        platform.never()
    }

    /// `UIKit.UIResponder.keyboardAnimationCurveUserInfoKey`.
    #[cfg_attr(
        rydshift,
        rydshift_tool::apple(static_property = "keyboardAnimationCurveUserInfoKey", nonisolated)
    )]
    pub fn keyboard_animation_curve_user_info_key(platform: Platform) -> String {
        platform.never()
    }

    /// `UIKit.UIResponder.keyboardIsLocalUserInfoKey`.
    #[cfg_attr(
        rydshift,
        rydshift_tool::apple(static_property = "keyboardIsLocalUserInfoKey", nonisolated)
    )]
    pub fn keyboard_is_local_user_info_key(platform: Platform) -> String {
        platform.never()
    }

    /// `UIKit.UIResponder.keyboardWillChangeFrameNotification`.
    #[cfg_attr(
        rydshift,
        rydshift_tool::apple(static_property = "keyboardWillChangeFrameNotification", nonisolated)
    )]
    pub fn keyboard_will_change_frame_notification(platform: Platform) -> NsNotificationName {
        platform.never()
    }
}

impl UiResponder {
    /// `UIKit.UIResponder.keyboardDidChangeFrameNotification`.
    #[cfg_attr(
        rydshift,
        rydshift_tool::apple(static_property = "keyboardDidChangeFrameNotification", nonisolated)
    )]
    pub fn keyboard_did_change_frame_notification(platform: Platform) -> NsNotificationName {
        platform.never()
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
