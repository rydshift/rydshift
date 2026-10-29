// UIKit, the interface of iOS and Mac Catalyst.
//
// Written by `tooling/apple/` from the symbol graphs of Xcode build 17F42's SDKs:
// `pixi run generate:apple` writes it again; never edit it.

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

impl UiActivityViewControllerCollaborationModeRestriction {
    /// `UIKit.UIActivityViewController.CollaborationModeRestriction.description()`.
    #[cfg_attr(rydshift, rydshift_tool::apple(method = "description()"))]
    pub fn description(&self) -> String {
        match self.absent {}
    }

    /// `UIKit.UIActivityViewController.CollaborationModeRestriction.init(coder:)`.
    #[cfg_attr(rydshift, rydshift_tool::apple(init = "init(coder:)"))]
    pub fn with_coder(
        main: MainThread,
        coder: &NsCoder,
    ) -> Option<UiActivityViewControllerCollaborationModeRestriction> {
        let _ = coder;
        main.never()
    }

    /// `UIKit.UIActivityViewController.CollaborationModeRestriction.init()`.
    #[cfg_attr(rydshift, rydshift_tool::apple(init = "init()"))]
    pub fn new(main: MainThread) -> UiActivityViewControllerCollaborationModeRestriction {
        main.never()
    }

    /// `UIKit.UIActivityViewController.CollaborationModeRestriction.encode(with:)`.
    #[cfg_attr(rydshift, rydshift_tool::apple(method = "encode(with:)"))]
    pub fn encode(&self, coder: &NsCoder) {
        let _ = coder;
        match self.absent {}
    }

    /// `UIKit.UIActivityViewController.CollaborationModeRestriction.supportsSecureCoding`.
    #[cfg_attr(
        rydshift,
        rydshift_tool::apple(static_property = "supportsSecureCoding")
    )]
    pub fn supports_secure_coding(main: MainThread) -> bool {
        main.never()
    }
}

/// `any UIKit.UIAdaptivePresentationControllerDelegate`.
#[cfg_attr(
    rydshift,
    rydshift_tool::apple(
        protocol = "UIKit.UIAdaptivePresentationControllerDelegate",
        main_actor
    )
)]
pub struct AnyUiAdaptivePresentationControllerDelegate {
    pub(crate) absent: Absent,
    /// Keeps the value on the main thread, which made it.
    local: PhantomData<*const ()>,
}

impl Clone for AnyUiAdaptivePresentationControllerDelegate {
    #[cfg_attr(rydshift, rydshift_tool::apple(identity))]
    fn clone(&self) -> Self {
        let _ = self.local;
        match self.absent {}
    }
}

impl AnyUiAdaptivePresentationControllerDelegate {
    /// Whether `other` is the same object.
    #[cfg_attr(rydshift, rydshift_tool::apple(identical))]
    pub fn identical(&self, other: &AnyUiAdaptivePresentationControllerDelegate) -> bool {
        let _ = other;
        match self.absent {}
    }
}

impl AnyUiAdaptivePresentationControllerDelegate {
    /// An object that conforms to `UIKit.UIAdaptivePresentationControllerDelegate` by `value`'s impl of `UiAdaptivePresentationControllerDelegate`, holding `value` until
    /// the platform and Rust let go of it.
    #[cfg_attr(rydshift, rydshift_tool::apple(adapt))]
    pub fn new<T: UiAdaptivePresentationControllerDelegate>(
        main: MainThread,
        value: T,
    ) -> AnyUiAdaptivePresentationControllerDelegate {
        let _ = value;
        main.never()
    }
}
