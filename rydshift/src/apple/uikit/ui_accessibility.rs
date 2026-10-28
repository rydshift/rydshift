// UIKit, the interface of iOS and Mac Catalyst.
//
// Written by `tooling/apple/` from the symbol graphs of Xcode build 17F42's SDKs:
// `pixi run generate:apple` writes it again; never edit it.

/// `UIKit.UIAccessibility`.
#[cfg_attr(rydshift, rydshift_tool::apple(structure = "UIKit.UIAccessibility"))]
pub struct UiAccessibility {
    pub(crate) absent: Absent,
}

impl Clone for UiAccessibility {
    #[cfg_attr(rydshift, rydshift_tool::apple(identity))]
    fn clone(&self) -> Self {
        match self.absent {}
    }
}

impl UiAccessibility {
    /// `UIKit.UIAccessibility.guidedAccessErrorDomain`.
    #[cfg_attr(
        rydshift,
        rydshift_tool::apple(static_property = "guidedAccessErrorDomain")
    )]
    pub fn guided_access_error_domain(platform: Platform) -> String {
        platform.never()
    }

    /// `UIKit.UIAccessibility.guidedAccessRestrictionState(forIdentifier:)`.
    #[cfg_attr(
        rydshift,
        rydshift_tool::apple(
            static_method = "guidedAccessRestrictionState(forIdentifier:)",
            main_actor
        )
    )]
    pub fn guided_access_restriction_state(
        main: MainThread,
        restriction_identifier: &str,
    ) -> UiAccessibilityGuidedAccessRestrictionState {
        let _ = restriction_identifier;
        main.never()
    }

    /// `UIKit.UIAccessibility.announcementDidFinishNotification`.
    #[cfg_attr(
        rydshift,
        rydshift_tool::apple(static_property = "announcementDidFinishNotification")
    )]
    pub fn announcement_did_finish_notification(platform: Platform) -> NsNotificationName {
        platform.never()
    }

    /// `UIKit.UIAccessibility.announcementStringValueUserInfoKey`.
    #[cfg_attr(
        rydshift,
        rydshift_tool::apple(static_property = "announcementStringValueUserInfoKey")
    )]
    pub fn announcement_string_value_user_info_key(platform: Platform) -> String {
        platform.never()
    }

    /// `UIKit.UIAccessibility.announcementWasSuccessfulUserInfoKey`.
    #[cfg_attr(
        rydshift,
        rydshift_tool::apple(static_property = "announcementWasSuccessfulUserInfoKey")
    )]
    pub fn announcement_was_successful_user_info_key(platform: Platform) -> String {
        platform.never()
    }

    /// `UIKit.UIAccessibility.elementFocusedNotification`.
    #[cfg_attr(
        rydshift,
        rydshift_tool::apple(static_property = "elementFocusedNotification")
    )]
    pub fn element_focused_notification(platform: Platform) -> NsNotificationName {
        platform.never()
    }

    /// `UIKit.UIAccessibility.focusedElementUserInfoKey`.
    #[cfg_attr(
        rydshift,
        rydshift_tool::apple(static_property = "focusedElementUserInfoKey")
    )]
    pub fn focused_element_user_info_key(platform: Platform) -> String {
        platform.never()
    }

    /// `UIKit.UIAccessibility.unfocusedElementUserInfoKey`.
    #[cfg_attr(
        rydshift,
        rydshift_tool::apple(static_property = "unfocusedElementUserInfoKey")
    )]
    pub fn unfocused_element_user_info_key(platform: Platform) -> String {
        platform.never()
    }

    /// `UIKit.UIAccessibility.assistiveTechnologyUserInfoKey`.
    #[cfg_attr(
        rydshift,
        rydshift_tool::apple(static_property = "assistiveTechnologyUserInfoKey")
    )]
    pub fn assistive_technology_user_info_key(platform: Platform) -> String {
        platform.never()
    }

    /// `UIKit.UIAccessibility.convertToScreenCoordinates(_:in:)`.
    #[cfg_attr(
        rydshift,
        rydshift_tool::apple(static_method = "convertToScreenCoordinates(_:in:)", main_actor)
    )]
    pub fn convert_to_screen_coordinates_in_cg_rect(
        main: MainThread,
        rect: CgRect,
        view: &UiView,
    ) -> CgRect {
        let _ = (rect, view);
        main.never()
    }
}

impl UiAccessibility {
    /// `UIKit.UIAccessibility.convertToScreenCoordinates(_:in:)`.
    #[cfg_attr(
        rydshift,
        rydshift_tool::apple(static_method = "convertToScreenCoordinates(_:in:)", main_actor)
    )]
    pub fn convert_to_screen_coordinates_in_ui_bezier_path(
        main: MainThread,
        path: &UiBezierPath,
        view: &UiView,
    ) -> UiBezierPath {
        let _ = (path, view);
        main.never()
    }

    /// `UIKit.UIAccessibility.post(notification:argument:)`.
    #[cfg_attr(
        rydshift,
        rydshift_tool::apple(static_method = "post(notification:argument:)", main_actor)
    )]
    pub fn post(
        main: MainThread,
        notification: &UiAccessibilityNotification,
        argument: Option<&NsObject>,
    ) {
        let _ = (notification, argument);
        main.never()
    }

    /// `UIKit.UIAccessibility.isVoiceOverRunning`.
    #[cfg_attr(
        rydshift,
        rydshift_tool::apple(static_property = "isVoiceOverRunning", main_actor)
    )]
    pub fn is_voice_over_running(main: MainThread) -> bool {
        main.never()
    }

    /// `UIKit.UIAccessibility.voiceOverStatusDidChangeNotification`.
    #[cfg_attr(
        rydshift,
        rydshift_tool::apple(static_property = "voiceOverStatusDidChangeNotification")
    )]
    pub fn voice_over_status_did_change_notification(platform: Platform) -> NsNotificationName {
        platform.never()
    }

    /// `UIKit.UIAccessibility.isMonoAudioEnabled`.
    #[cfg_attr(
        rydshift,
        rydshift_tool::apple(static_property = "isMonoAudioEnabled", main_actor)
    )]
    pub fn is_mono_audio_enabled(main: MainThread) -> bool {
        main.never()
    }

    /// `UIKit.UIAccessibility.monoAudioStatusDidChangeNotification`.
    #[cfg_attr(
        rydshift,
        rydshift_tool::apple(static_property = "monoAudioStatusDidChangeNotification")
    )]
    pub fn mono_audio_status_did_change_notification(platform: Platform) -> NsNotificationName {
        platform.never()
    }

    /// `UIKit.UIAccessibility.isClosedCaptioningEnabled`.
    #[cfg_attr(
        rydshift,
        rydshift_tool::apple(static_property = "isClosedCaptioningEnabled", main_actor)
    )]
    pub fn is_closed_captioning_enabled(main: MainThread) -> bool {
        main.never()
    }

    /// `UIKit.UIAccessibility.closedCaptioningStatusDidChangeNotification`.
    #[cfg_attr(
        rydshift,
        rydshift_tool::apple(static_property = "closedCaptioningStatusDidChangeNotification")
    )]
    pub fn closed_captioning_status_did_change_notification(
        platform: Platform,
    ) -> NsNotificationName {
        platform.never()
    }

    /// `UIKit.UIAccessibility.isInvertColorsEnabled`.
    #[cfg_attr(
        rydshift,
        rydshift_tool::apple(static_property = "isInvertColorsEnabled", main_actor)
    )]
    pub fn is_invert_colors_enabled(main: MainThread) -> bool {
        main.never()
    }

    /// `UIKit.UIAccessibility.invertColorsStatusDidChangeNotification`.
    #[cfg_attr(
        rydshift,
        rydshift_tool::apple(static_property = "invertColorsStatusDidChangeNotification")
    )]
    pub fn invert_colors_status_did_change_notification(platform: Platform) -> NsNotificationName {
        platform.never()
    }
}
