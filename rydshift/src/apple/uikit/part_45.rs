// UIKit, the interface of iOS and Mac Catalyst.
//
// Written by `tooling/apple/` from the symbol graphs of Xcode build 17F42's SDKs:
// `pixi run generate:apple` writes it again; never edit it.

impl UiAccessibility {
    /// `UIKit.UIAccessibility.prefersCrossFadeTransitions`.
    #[cfg_attr(
        rydshift,
        rydshift_tool::apple(static_property = "prefersCrossFadeTransitions", main_actor)
    )]
    pub fn prefers_cross_fade_transitions(main: MainThread) -> bool {
        main.never()
    }

    /// `UIKit.UIAccessibility.prefersCrossFadeTransitionsStatusDidChange`.
    #[cfg_attr(
        rydshift,
        rydshift_tool::apple(static_property = "prefersCrossFadeTransitionsStatusDidChange")
    )]
    pub fn prefers_cross_fade_transitions_status_did_change(
        platform: Platform,
    ) -> NsNotificationName {
        platform.never()
    }

    /// `UIKit.UIAccessibility.isVideoAutoplayEnabled`.
    #[cfg_attr(
        rydshift,
        rydshift_tool::apple(static_property = "isVideoAutoplayEnabled", main_actor)
    )]
    pub fn is_video_autoplay_enabled(main: MainThread) -> bool {
        main.never()
    }

    /// `UIKit.UIAccessibility.videoAutoplayStatusDidChangeNotification`.
    #[cfg_attr(
        rydshift,
        rydshift_tool::apple(static_property = "videoAutoplayStatusDidChangeNotification")
    )]
    pub fn video_autoplay_status_did_change_notification(platform: Platform) -> NsNotificationName {
        platform.never()
    }

    /// `UIKit.UIAccessibility.isDarkerSystemColorsEnabled`.
    #[cfg_attr(
        rydshift,
        rydshift_tool::apple(static_property = "isDarkerSystemColorsEnabled", main_actor)
    )]
    pub fn is_darker_system_colors_enabled(main: MainThread) -> bool {
        main.never()
    }

    /// `UIKit.UIAccessibility.darkerSystemColorsStatusDidChangeNotification`.
    #[cfg_attr(
        rydshift,
        rydshift_tool::apple(static_property = "darkerSystemColorsStatusDidChangeNotification")
    )]
    pub fn darker_system_colors_status_did_change_notification(
        platform: Platform,
    ) -> NsNotificationName {
        platform.never()
    }

    /// `UIKit.UIAccessibility.isSwitchControlRunning`.
    #[cfg_attr(
        rydshift,
        rydshift_tool::apple(static_property = "isSwitchControlRunning", main_actor)
    )]
    pub fn is_switch_control_running(main: MainThread) -> bool {
        main.never()
    }

    /// `UIKit.UIAccessibility.switchControlStatusDidChangeNotification`.
    #[cfg_attr(
        rydshift,
        rydshift_tool::apple(static_property = "switchControlStatusDidChangeNotification")
    )]
    pub fn switch_control_status_did_change_notification(platform: Platform) -> NsNotificationName {
        platform.never()
    }

    /// `UIKit.UIAccessibility.isSpeakSelectionEnabled`.
    #[cfg_attr(
        rydshift,
        rydshift_tool::apple(static_property = "isSpeakSelectionEnabled", main_actor)
    )]
    pub fn is_speak_selection_enabled(main: MainThread) -> bool {
        main.never()
    }

    /// `UIKit.UIAccessibility.speakSelectionStatusDidChangeNotification`.
    #[cfg_attr(
        rydshift,
        rydshift_tool::apple(static_property = "speakSelectionStatusDidChangeNotification")
    )]
    pub fn speak_selection_status_did_change_notification(
        platform: Platform,
    ) -> NsNotificationName {
        platform.never()
    }
}

impl UiAccessibility {
    /// `UIKit.UIAccessibility.isSpeakScreenEnabled`.
    #[cfg_attr(
        rydshift,
        rydshift_tool::apple(static_property = "isSpeakScreenEnabled", main_actor)
    )]
    pub fn is_speak_screen_enabled(main: MainThread) -> bool {
        main.never()
    }

    /// `UIKit.UIAccessibility.speakScreenStatusDidChangeNotification`.
    #[cfg_attr(
        rydshift,
        rydshift_tool::apple(static_property = "speakScreenStatusDidChangeNotification")
    )]
    pub fn speak_screen_status_did_change_notification(platform: Platform) -> NsNotificationName {
        platform.never()
    }

    /// `UIKit.UIAccessibility.isShakeToUndoEnabled`.
    #[cfg_attr(
        rydshift,
        rydshift_tool::apple(static_property = "isShakeToUndoEnabled", main_actor)
    )]
    pub fn is_shake_to_undo_enabled(main: MainThread) -> bool {
        main.never()
    }

    /// `UIKit.UIAccessibility.shakeToUndoDidChangeNotification`.
    #[cfg_attr(
        rydshift,
        rydshift_tool::apple(static_property = "shakeToUndoDidChangeNotification")
    )]
    pub fn shake_to_undo_did_change_notification(platform: Platform) -> NsNotificationName {
        platform.never()
    }

    /// `UIKit.UIAccessibility.isAssistiveTouchRunning`.
    #[cfg_attr(
        rydshift,
        rydshift_tool::apple(static_property = "isAssistiveTouchRunning", main_actor)
    )]
    pub fn is_assistive_touch_running(main: MainThread) -> bool {
        main.never()
    }

    /// `UIKit.UIAccessibility.assistiveTouchStatusDidChangeNotification`.
    #[cfg_attr(
        rydshift,
        rydshift_tool::apple(static_property = "assistiveTouchStatusDidChangeNotification")
    )]
    pub fn assistive_touch_status_did_change_notification(
        platform: Platform,
    ) -> NsNotificationName {
        platform.never()
    }

    /// `UIKit.UIAccessibility.shouldDifferentiateWithoutColor`.
    #[cfg_attr(
        rydshift,
        rydshift_tool::apple(static_property = "shouldDifferentiateWithoutColor", main_actor)
    )]
    pub fn should_differentiate_without_color(main: MainThread) -> bool {
        main.never()
    }

    /// `UIKit.UIAccessibility.differentiateWithoutColorDidChangeNotification`.
    #[cfg_attr(
        rydshift,
        rydshift_tool::apple(static_property = "differentiateWithoutColorDidChangeNotification")
    )]
    pub fn differentiate_without_color_did_change_notification(
        platform: Platform,
    ) -> NsNotificationName {
        platform.never()
    }

    /// `UIKit.UIAccessibility.isOnOffSwitchLabelsEnabled`.
    #[cfg_attr(
        rydshift,
        rydshift_tool::apple(static_property = "isOnOffSwitchLabelsEnabled", main_actor)
    )]
    pub fn is_on_off_switch_labels_enabled(main: MainThread) -> bool {
        main.never()
    }

    /// `UIKit.UIAccessibility.onOffSwitchLabelsDidChangeNotification`.
    #[cfg_attr(
        rydshift,
        rydshift_tool::apple(static_property = "onOffSwitchLabelsDidChangeNotification")
    )]
    pub fn on_off_switch_labels_did_change_notification(platform: Platform) -> NsNotificationName {
        platform.never()
    }
}
