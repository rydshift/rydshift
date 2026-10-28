// UIKit, the interface of iOS and Mac Catalyst.
//
// Written by `tooling/apple/` from the symbol graphs of Xcode build 17F42's SDKs:
// `pixi run generate:apple` writes it again; never edit it.

/// `UIKit.NSUIViewToolbarItem`.
#[cfg_attr(
    rydshift,
    rydshift_tool::apple(class = "UIKit.NSUIViewToolbarItem", available = "macCatalyst 18.0")
)]
pub struct NsuiViewToolbarItem {
    pub(crate) absent: Absent,
}

impl Clone for NsuiViewToolbarItem {
    #[cfg_attr(rydshift, rydshift_tool::apple(identity))]
    fn clone(&self) -> Self {
        match self.absent {}
    }
}

impl NsuiViewToolbarItem {
    /// Whether `other` is the same object.
    #[cfg_attr(rydshift, rydshift_tool::apple(identical))]
    pub fn identical(&self, other: &NsuiViewToolbarItem) -> bool {
        let _ = other;
        match self.absent {}
    }
}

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
