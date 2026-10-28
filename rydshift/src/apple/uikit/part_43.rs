// UIKit, the interface of iOS and Mac Catalyst.
//
// Written by `tooling/apple/` from the symbol graphs of Xcode build 17F42's SDKs:
// `pixi run generate:apple` writes it again; never edit it.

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

impl UiAccessibility {
    /// `UIKit.UIAccessibility.hearingDevicePairedEar`.
    #[cfg_attr(
        rydshift,
        rydshift_tool::apple(static_property = "hearingDevicePairedEar", main_actor)
    )]
    pub fn hearing_device_paired_ear(main: MainThread) -> UiAccessibilityHearingDeviceEar {
        main.never()
    }

    /// `UIKit.UIAccessibility.hearingDevicePairedEarDidChangeNotification`.
    #[cfg_attr(
        rydshift,
        rydshift_tool::apple(static_property = "hearingDevicePairedEarDidChangeNotification")
    )]
    pub fn hearing_device_paired_ear_did_change_notification(
        platform: Platform,
    ) -> NsNotificationName {
        platform.never()
    }

    /// `UIKit.UIAccessibility.zoomFocusChanged(zoomType:toFrame:in:)`.
    #[cfg_attr(
        rydshift,
        rydshift_tool::apple(static_method = "zoomFocusChanged(zoomType:toFrame:in:)", main_actor)
    )]
    pub fn zoom_focus_changed(
        main: MainThread,
        type_: UiAccessibilityZoomType,
        frame: CgRect,
        view: &UiView,
    ) {
        let _ = (type_, frame, view);
        main.never()
    }

    /// `UIKit.UIAccessibility.registerGestureConflictWithZoom()`.
    #[cfg_attr(
        rydshift,
        rydshift_tool::apple(static_method = "registerGestureConflictWithZoom()", main_actor)
    )]
    pub fn register_gesture_conflict_with_zoom(main: MainThread) {
        main.never()
    }
}

/// `UIKit.UIAccessibility.AssistiveTechnologyIdentifier`.
#[cfg_attr(
    rydshift,
    rydshift_tool::apple(structure = "UIKit.UIAccessibility.AssistiveTechnologyIdentifier")
)]
pub struct UiAccessibilityAssistiveTechnologyIdentifier {
    pub(crate) absent: Absent,
}

impl Clone for UiAccessibilityAssistiveTechnologyIdentifier {
    #[cfg_attr(rydshift, rydshift_tool::apple(identity))]
    fn clone(&self) -> Self {
        match self.absent {}
    }
}

impl UiAccessibilityAssistiveTechnologyIdentifier {
    /// `UIKit.UIAccessibility.AssistiveTechnologyIdentifier.init(rawValue:)`.
    #[cfg_attr(rydshift, rydshift_tool::apple(init = "init(rawValue:)"))]
    pub fn with_raw_value(
        platform: Platform,
        raw_value: &str,
    ) -> UiAccessibilityAssistiveTechnologyIdentifier {
        let _ = raw_value;
        platform.never()
    }

    /// `UIKit.UIAccessibility.AssistiveTechnologyIdentifier.notificationSwitchControl`.
    #[cfg_attr(
        rydshift,
        rydshift_tool::apple(static_property = "notificationSwitchControl")
    )]
    pub fn notification_switch_control(
        platform: Platform,
    ) -> UiAccessibilityAssistiveTechnologyIdentifier {
        platform.never()
    }

    /// `UIKit.UIAccessibility.AssistiveTechnologyIdentifier.notificationVoiceOver`.
    #[cfg_attr(
        rydshift,
        rydshift_tool::apple(static_property = "notificationVoiceOver")
    )]
    pub fn notification_voice_over(
        platform: Platform,
    ) -> UiAccessibilityAssistiveTechnologyIdentifier {
        platform.never()
    }
}

/// `UIKit.UIAccessibilityContainerType`.
#[cfg_attr(
    rydshift,
    rydshift_tool::apple(cases = "UIKit.UIAccessibilityContainerType")
)]
#[derive(Clone, Copy, PartialEq, Eq, Hash, Debug)]
pub enum UiAccessibilityContainerType {
    #[cfg_attr(rydshift, rydshift_tool::apple(case = "none"))]
    None,
    #[cfg_attr(rydshift, rydshift_tool::apple(case = "dataTable"))]
    DataTable,
    #[cfg_attr(rydshift, rydshift_tool::apple(case = "list"))]
    List,
    #[cfg_attr(rydshift, rydshift_tool::apple(case = "landmark"))]
    Landmark,
    #[cfg_attr(rydshift, rydshift_tool::apple(case = "semanticGroup"))]
    SemanticGroup,
}

/// `UIKit.UIAccessibilityContrast`.
#[cfg_attr(
    rydshift,
    rydshift_tool::apple(cases = "UIKit.UIAccessibilityContrast")
)]
#[derive(Clone, Copy, PartialEq, Eq, Hash, Debug)]
pub enum UiAccessibilityContrast {
    #[cfg_attr(rydshift, rydshift_tool::apple(case = "unspecified"))]
    Unspecified,
    #[cfg_attr(rydshift, rydshift_tool::apple(case = "normal"))]
    Normal,
    #[cfg_attr(rydshift, rydshift_tool::apple(case = "high"))]
    High,
}
