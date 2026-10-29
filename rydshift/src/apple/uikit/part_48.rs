// UIKit, the interface of iOS and Mac Catalyst.
//
// Written by `tooling/apple/` from the symbol graphs of Xcode build 17F42's SDKs:
// `pixi run generate:apple` writes it again; never edit it.

impl UiAccessibility {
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
}

impl UiAccessibility {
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
}
