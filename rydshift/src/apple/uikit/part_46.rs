// UIKit, the interface of iOS and Mac Catalyst.
//
// Written by `tooling/apple/` from the symbol graphs of Xcode build 17F42's SDKs:
// `pixi run generate:apple` writes it again; never edit it.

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

/// `UIKit.UIAccessibilityCustomAction`.
#[cfg_attr(
    rydshift,
    rydshift_tool::apple(class = "UIKit.UIAccessibilityCustomAction", main_actor)
)]
pub struct UiAccessibilityCustomAction {
    pub(crate) absent: Absent,
    /// Keeps the value on the main thread, which made it.
    local: PhantomData<*const ()>,
}

impl Clone for UiAccessibilityCustomAction {
    #[cfg_attr(rydshift, rydshift_tool::apple(identity))]
    fn clone(&self) -> Self {
        let _ = self.local;
        match self.absent {}
    }
}

impl UiAccessibilityCustomAction {
    /// The value as a `ObjectiveC.NSObject`, a class it descends from.
    #[cfg_attr(rydshift, rydshift_tool::apple(upcast))]
    pub fn as_ns_object(&self) -> NsObject {
        match self.absent {}
    }

    /// The value, where `object` is a `UIKit.UIAccessibilityCustomAction`.
    #[cfg_attr(rydshift, rydshift_tool::apple(downcast))]
    pub fn downcast(object: &NsObject) -> Option<UiAccessibilityCustomAction> {
        let _ = object;
        None
    }

    /// Whether `other` is the same object.
    #[cfg_attr(rydshift, rydshift_tool::apple(identical))]
    pub fn identical(&self, other: &UiAccessibilityCustomAction) -> bool {
        let _ = other;
        match self.absent {}
    }
}
