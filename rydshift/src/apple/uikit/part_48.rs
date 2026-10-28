// UIKit, the interface of iOS and Mac Catalyst.
//
// Written by `tooling/apple/` from the symbol graphs of Xcode build 17F42's SDKs:
// `pixi run generate:apple` writes it again; never edit it.

impl UiAccessibility {
    /// `UIKit.UIAccessibility.isGuidedAccessEnabled`.
    #[cfg_attr(
        rydshift,
        rydshift_tool::apple(static_property = "isGuidedAccessEnabled", main_actor)
    )]
    pub fn is_guided_access_enabled(main: MainThread) -> bool {
        main.never()
    }

    /// `UIKit.UIAccessibility.guidedAccessStatusDidChangeNotification`.
    #[cfg_attr(
        rydshift,
        rydshift_tool::apple(static_property = "guidedAccessStatusDidChangeNotification")
    )]
    pub fn guided_access_status_did_change_notification(platform: Platform) -> NsNotificationName {
        platform.never()
    }

    /// `UIKit.UIAccessibility.isBoldTextEnabled`.
    #[cfg_attr(
        rydshift,
        rydshift_tool::apple(static_property = "isBoldTextEnabled", main_actor)
    )]
    pub fn is_bold_text_enabled(main: MainThread) -> bool {
        main.never()
    }

    /// `UIKit.UIAccessibility.boldTextStatusDidChangeNotification`.
    #[cfg_attr(
        rydshift,
        rydshift_tool::apple(static_property = "boldTextStatusDidChangeNotification")
    )]
    pub fn bold_text_status_did_change_notification(platform: Platform) -> NsNotificationName {
        platform.never()
    }

    /// `UIKit.UIAccessibility.isGrayscaleEnabled`.
    #[cfg_attr(
        rydshift,
        rydshift_tool::apple(static_property = "isGrayscaleEnabled", main_actor)
    )]
    pub fn is_grayscale_enabled(main: MainThread) -> bool {
        main.never()
    }

    /// `UIKit.UIAccessibility.grayscaleStatusDidChangeNotification`.
    #[cfg_attr(
        rydshift,
        rydshift_tool::apple(static_property = "grayscaleStatusDidChangeNotification")
    )]
    pub fn grayscale_status_did_change_notification(platform: Platform) -> NsNotificationName {
        platform.never()
    }

    /// `UIKit.UIAccessibility.isReduceTransparencyEnabled`.
    #[cfg_attr(
        rydshift,
        rydshift_tool::apple(static_property = "isReduceTransparencyEnabled", main_actor)
    )]
    pub fn is_reduce_transparency_enabled(main: MainThread) -> bool {
        main.never()
    }

    /// `UIKit.UIAccessibility.reduceTransparencyStatusDidChangeNotification`.
    #[cfg_attr(
        rydshift,
        rydshift_tool::apple(static_property = "reduceTransparencyStatusDidChangeNotification")
    )]
    pub fn reduce_transparency_status_did_change_notification(
        platform: Platform,
    ) -> NsNotificationName {
        platform.never()
    }

    /// `UIKit.UIAccessibility.isReduceMotionEnabled`.
    #[cfg_attr(
        rydshift,
        rydshift_tool::apple(static_property = "isReduceMotionEnabled", main_actor)
    )]
    pub fn is_reduce_motion_enabled(main: MainThread) -> bool {
        main.never()
    }

    /// `UIKit.UIAccessibility.reduceMotionStatusDidChangeNotification`.
    #[cfg_attr(
        rydshift,
        rydshift_tool::apple(static_property = "reduceMotionStatusDidChangeNotification")
    )]
    pub fn reduce_motion_status_did_change_notification(platform: Platform) -> NsNotificationName {
        platform.never()
    }
}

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
