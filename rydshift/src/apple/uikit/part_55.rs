// UIKit, the interface of iOS and Mac Catalyst.
//
// Written by `tooling/apple/` from the symbol graphs of Xcode build 17F42's SDKs:
// `pixi run generate:apple` writes it again; never edit it.

impl UiActivityViewController {
    /// `UIKit.UIActivityViewController.init(activityItems:applicationActivities:)`.
    #[cfg_attr(
        rydshift,
        rydshift_tool::apple(init = "init(activityItems:applicationActivities:)")
    )]
    pub fn with_activity_items_application_activities(
        main: MainThread,
        activity_items: &[&NsObject],
        application_activities: Option<&[&UiActivity]>,
    ) -> UiActivityViewController {
        let _ = (activity_items, application_activities);
        main.never()
    }

    /// `UIKit.UIActivityViewController.excludedActivityTypes`.
    #[cfg_attr(rydshift, rydshift_tool::apple(property = "excludedActivityTypes"))]
    pub fn excluded_activity_types(&self) -> Option<Vec<UiActivityActivityType>> {
        match self.absent {}
    }

    /// Sets `UIKit.UIActivityViewController.excludedActivityTypes`.
    #[cfg_attr(
        rydshift,
        rydshift_tool::apple(property = "excludedActivityTypes", set)
    )]
    pub fn set_excluded_activity_types(&self, value: Option<&[&UiActivityActivityType]>) {
        let _ = value;
        match self.absent {}
    }

    /// `UIKit.UIActivityViewController.excludedActivitySectionTypes`.
    #[cfg_attr(
        rydshift,
        rydshift_tool::apple(property = "excludedActivitySectionTypes")
    )]
    pub fn excluded_activity_section_types(&self) -> UiActivitySectionTypes {
        match self.absent {}
    }

    /// Sets `UIKit.UIActivityViewController.excludedActivitySectionTypes`.
    #[cfg_attr(
        rydshift,
        rydshift_tool::apple(property = "excludedActivitySectionTypes", set)
    )]
    pub fn set_excluded_activity_section_types(&self, value: &UiActivitySectionTypes) {
        let _ = value;
        match self.absent {}
    }

    /// `UIKit.UIActivityViewController.allowsProminentActivity`.
    #[cfg_attr(rydshift, rydshift_tool::apple(property = "allowsProminentActivity"))]
    pub fn allows_prominent_activity(&self) -> bool {
        match self.absent {}
    }

    /// Sets `UIKit.UIActivityViewController.allowsProminentActivity`.
    #[cfg_attr(
        rydshift,
        rydshift_tool::apple(property = "allowsProminentActivity", set)
    )]
    pub fn set_allows_prominent_activity(&self, value: bool) {
        let _ = value;
        match self.absent {}
    }
}

/// `UIKit.UIActivityViewController.CollaborationModeRestriction`.
#[cfg_attr(
    rydshift,
    rydshift_tool::apple(
        class = "UIKit.UIActivityViewController.CollaborationModeRestriction",
        main_actor
    )
)]
pub struct UiActivityViewControllerCollaborationModeRestriction {
    pub(crate) absent: Absent,
    /// Keeps the value on the main thread, which made it.
    local: PhantomData<*const ()>,
}

impl Clone for UiActivityViewControllerCollaborationModeRestriction {
    #[cfg_attr(rydshift, rydshift_tool::apple(identity))]
    fn clone(&self) -> Self {
        let _ = self.local;
        match self.absent {}
    }
}

impl UiActivityViewControllerCollaborationModeRestriction {
    /// The value as a `ObjectiveC.NSObject`, a class it descends from.
    #[cfg_attr(rydshift, rydshift_tool::apple(upcast))]
    pub fn as_ns_object(&self) -> NsObject {
        match self.absent {}
    }

    /// The value, where `object` is a `UIKit.UIActivityViewController.CollaborationModeRestriction`.
    #[cfg_attr(rydshift, rydshift_tool::apple(downcast))]
    pub fn downcast(
        object: &NsObject,
    ) -> Option<UiActivityViewControllerCollaborationModeRestriction> {
        let _ = object;
        None
    }

    /// Whether `other` is the same object.
    #[cfg_attr(rydshift, rydshift_tool::apple(identical))]
    pub fn identical(&self, other: &UiActivityViewControllerCollaborationModeRestriction) -> bool {
        let _ = other;
        match self.absent {}
    }
}

impl UiActivityViewControllerCollaborationModeRestriction {
    /// `UIKit.UIActivityViewController.CollaborationModeRestriction.disabledMode`.
    #[cfg_attr(rydshift, rydshift_tool::apple(property = "disabledMode"))]
    pub fn disabled_mode(&self) -> UiActivityCollaborationMode {
        match self.absent {}
    }

    /// `UIKit.UIActivityViewController.CollaborationModeRestriction.alertTitle`.
    #[cfg_attr(rydshift, rydshift_tool::apple(property = "alertTitle"))]
    pub fn alert_title(&self) -> Option<String> {
        match self.absent {}
    }

    /// `UIKit.UIActivityViewController.CollaborationModeRestriction.alertMessage`.
    #[cfg_attr(rydshift, rydshift_tool::apple(property = "alertMessage"))]
    pub fn alert_message(&self) -> Option<String> {
        match self.absent {}
    }

    /// `UIKit.UIActivityViewController.CollaborationModeRestriction.alertDismissButtonTitle`.
    #[cfg_attr(rydshift, rydshift_tool::apple(property = "alertDismissButtonTitle"))]
    pub fn alert_dismiss_button_title(&self) -> Option<String> {
        match self.absent {}
    }

    /// `UIKit.UIActivityViewController.CollaborationModeRestriction.alertRecoverySuggestionButtonTitle`.
    #[cfg_attr(
        rydshift,
        rydshift_tool::apple(property = "alertRecoverySuggestionButtonTitle")
    )]
    pub fn alert_recovery_suggestion_button_title(&self) -> Option<String> {
        match self.absent {}
    }

    /// `UIKit.UIActivityViewController.CollaborationModeRestriction.alertRecoverySuggestionButtonLaunchURL`.
    #[cfg_attr(
        rydshift,
        rydshift_tool::apple(property = "alertRecoverySuggestionButtonLaunchURL")
    )]
    pub fn alert_recovery_suggestion_button_launch_url(&self) -> Option<Url> {
        match self.absent {}
    }

    /// `UIKit.UIActivityViewController.CollaborationModeRestriction.init(disabledMode:)`.
    #[cfg_attr(rydshift, rydshift_tool::apple(init = "init(disabledMode:)"))]
    pub fn with_disabled_mode(
        main: MainThread,
        disabled_mode: UiActivityCollaborationMode,
    ) -> UiActivityViewControllerCollaborationModeRestriction {
        let _ = disabled_mode;
        main.never()
    }

    /// `UIKit.UIActivityViewController.CollaborationModeRestriction.init(disabledMode:alertTitle:alertMessage:)`.
    #[cfg_attr(
        rydshift,
        rydshift_tool::apple(init = "init(disabledMode:alertTitle:alertMessage:)")
    )]
    pub fn with_disabled_mode_alert_title_alert_message(
        main: MainThread,
        disabled_mode: UiActivityCollaborationMode,
        alert_title: &str,
        alert_message: &str,
    ) -> UiActivityViewControllerCollaborationModeRestriction {
        let _ = (disabled_mode, alert_title, alert_message);
        main.never()
    }

    /// `UIKit.UIActivityViewController.CollaborationModeRestriction.init(disabledMode:alertTitle:alertMessage:alertDismissButtonTitle:)`.
    #[cfg_attr(
        rydshift,
        rydshift_tool::apple(
            init = "init(disabledMode:alertTitle:alertMessage:alertDismissButtonTitle:)"
        )
    )]
    pub fn with_disabled_mode_alert_title_alert_message_alert_dismiss_button_title(
        main: MainThread,
        disabled_mode: UiActivityCollaborationMode,
        alert_title: &str,
        alert_message: &str,
        alert_dismiss_button_title: &str,
    ) -> UiActivityViewControllerCollaborationModeRestriction {
        let _ = (
            disabled_mode,
            alert_title,
            alert_message,
            alert_dismiss_button_title,
        );
        main.never()
    }

    /// `UIKit.UIActivityViewController.CollaborationModeRestriction.init(disabledMode:alertTitle:alertMessage:alertDismissButtonTitle:alertRecoverySuggestionButtonTitle:alertRecoverySuggestionButtonLaunch:)`.
    #[cfg_attr(
        rydshift,
        rydshift_tool::apple(
            init = "init(disabledMode:alertTitle:alertMessage:alertDismissButtonTitle:alertRecoverySuggestionButtonTitle:alertRecoverySuggestionButtonLaunch:)"
        )
    )]
    pub fn with_disabled_mode_alert_title_alert_message_alert_dismiss_button_title_alert_recovery_suggestion_button_title_alert_recovery_suggestion_button_launch(
        main: MainThread,
        disabled_mode: UiActivityCollaborationMode,
        alert_title: &str,
        alert_message: &str,
        alert_dismiss_button_title: &str,
        alert_recovery_suggestion_button_title: &str,
        alert_recovery_suggestion_button_launch_url: &Url,
    ) -> UiActivityViewControllerCollaborationModeRestriction {
        let _ = (
            disabled_mode,
            alert_title,
            alert_message,
            alert_dismiss_button_title,
            alert_recovery_suggestion_button_title,
            alert_recovery_suggestion_button_launch_url,
        );
        main.never()
    }
}
