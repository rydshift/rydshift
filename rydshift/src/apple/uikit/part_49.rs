// UIKit, the interface of iOS and Mac Catalyst.
//
// Written by `tooling/apple/` from the symbol graphs of Xcode build 17F42's SDKs:
// `pixi run generate:apple` writes it again; never edit it.

impl UiAccessibility {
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
}

impl UiAccessibility {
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

/// `any UIKit.UIAccessibilityContainerDataTable`.
#[cfg_attr(
    rydshift,
    rydshift_tool::apple(protocol = "UIKit.UIAccessibilityContainerDataTable", main_actor)
)]
pub struct AnyUiAccessibilityContainerDataTable {
    pub(crate) absent: Absent,
    /// Keeps the value on the main thread, which made it.
    local: PhantomData<*const ()>,
}

impl Clone for AnyUiAccessibilityContainerDataTable {
    #[cfg_attr(rydshift, rydshift_tool::apple(identity))]
    fn clone(&self) -> Self {
        let _ = self.local;
        match self.absent {}
    }
}

impl AnyUiAccessibilityContainerDataTable {
    /// Whether `other` is the same object.
    #[cfg_attr(rydshift, rydshift_tool::apple(identical))]
    pub fn identical(&self, other: &AnyUiAccessibilityContainerDataTable) -> bool {
        let _ = other;
        match self.absent {}
    }
}

impl AnyUiAccessibilityContainerDataTable {
    /// An object that conforms to `UIKit.UIAccessibilityContainerDataTable` by `value`'s impl of `UiAccessibilityContainerDataTable`, holding `value` until
    /// the platform and Rust let go of it.
    #[cfg_attr(rydshift, rydshift_tool::apple(adapt))]
    pub fn new<T: UiAccessibilityContainerDataTable>(
        main: MainThread,
        value: T,
    ) -> AnyUiAccessibilityContainerDataTable {
        let _ = value;
        main.never()
    }
}
