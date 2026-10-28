// AppKit, the Mac's interface.
//
// Written by `tooling/apple/` from the symbol graphs of Xcode build 17F42's SDKs:
// `pixi run generate:apple` writes it again; never edit it.

/// `AppKit.NSSharingServicePicker.CollaborationModeRestriction`.
#[cfg_attr(
    rydshift,
    rydshift_tool::apple(class = "AppKit.NSSharingServicePicker.CollaborationModeRestriction")
)]
pub struct NsSharingServicePickerCollaborationModeRestriction {
    pub(crate) absent: Absent,
}

impl Clone for NsSharingServicePickerCollaborationModeRestriction {
    #[cfg_attr(rydshift, rydshift_tool::apple(identity))]
    fn clone(&self) -> Self {
        match self.absent {}
    }
}

impl NsSharingServicePickerCollaborationModeRestriction {
    /// The value as a `ObjectiveC.NSObject`, a class it descends from.
    #[cfg_attr(rydshift, rydshift_tool::apple(upcast))]
    pub fn as_ns_object(&self) -> NsObject {
        match self.absent {}
    }

    /// The value, where `object` is a `AppKit.NSSharingServicePicker.CollaborationModeRestriction`.
    #[cfg_attr(rydshift, rydshift_tool::apple(downcast))]
    pub fn downcast(
        object: &NsObject,
    ) -> Option<NsSharingServicePickerCollaborationModeRestriction> {
        let _ = object;
        None
    }

    /// Whether `other` is the same object.
    #[cfg_attr(rydshift, rydshift_tool::apple(identical))]
    pub fn identical(&self, other: &NsSharingServicePickerCollaborationModeRestriction) -> bool {
        let _ = other;
        match self.absent {}
    }
}

impl NsSharingServicePickerCollaborationModeRestriction {
    /// `AppKit.NSSharingServicePicker.CollaborationModeRestriction.disabledMode`.
    #[cfg_attr(rydshift, rydshift_tool::apple(property = "disabledMode"))]
    pub fn disabled_mode(&self) -> NsSharingCollaborationMode {
        match self.absent {}
    }

    /// `AppKit.NSSharingServicePicker.CollaborationModeRestriction.alertTitle`.
    #[cfg_attr(rydshift, rydshift_tool::apple(property = "alertTitle"))]
    pub fn alert_title(&self) -> Option<String> {
        match self.absent {}
    }

    /// `AppKit.NSSharingServicePicker.CollaborationModeRestriction.alertMessage`.
    #[cfg_attr(rydshift, rydshift_tool::apple(property = "alertMessage"))]
    pub fn alert_message(&self) -> Option<String> {
        match self.absent {}
    }

    /// `AppKit.NSSharingServicePicker.CollaborationModeRestriction.alertDismissButtonTitle`.
    #[cfg_attr(rydshift, rydshift_tool::apple(property = "alertDismissButtonTitle"))]
    pub fn alert_dismiss_button_title(&self) -> Option<String> {
        match self.absent {}
    }

    /// `AppKit.NSSharingServicePicker.CollaborationModeRestriction.alertRecoverySuggestionButtonTitle`.
    #[cfg_attr(
        rydshift,
        rydshift_tool::apple(property = "alertRecoverySuggestionButtonTitle")
    )]
    pub fn alert_recovery_suggestion_button_title(&self) -> Option<String> {
        match self.absent {}
    }

    /// `AppKit.NSSharingServicePicker.CollaborationModeRestriction.alertRecoverySuggestionButtonLaunchURL`.
    #[cfg_attr(
        rydshift,
        rydshift_tool::apple(property = "alertRecoverySuggestionButtonLaunchURL")
    )]
    pub fn alert_recovery_suggestion_button_launch_url(&self) -> Option<Url> {
        match self.absent {}
    }

    /// `AppKit.NSSharingServicePicker.CollaborationModeRestriction.init(disabledMode:)`.
    #[cfg_attr(rydshift, rydshift_tool::apple(init = "init(disabledMode:)"))]
    pub fn with_disabled_mode(
        platform: Platform,
        disabled_mode: NsSharingCollaborationMode,
    ) -> NsSharingServicePickerCollaborationModeRestriction {
        let _ = disabled_mode;
        platform.never()
    }

    /// `AppKit.NSSharingServicePicker.CollaborationModeRestriction.init(disabledMode:alertTitle:alertMessage:)`.
    #[cfg_attr(
        rydshift,
        rydshift_tool::apple(init = "init(disabledMode:alertTitle:alertMessage:)")
    )]
    pub fn with_disabled_mode_alert_title_alert_message(
        platform: Platform,
        disabled_mode: NsSharingCollaborationMode,
        alert_title: &str,
        alert_message: &str,
    ) -> NsSharingServicePickerCollaborationModeRestriction {
        let _ = (disabled_mode, alert_title, alert_message);
        platform.never()
    }

    /// `AppKit.NSSharingServicePicker.CollaborationModeRestriction.init(disabledMode:alertTitle:alertMessage:alertDismissButtonTitle:)`.
    #[cfg_attr(
        rydshift,
        rydshift_tool::apple(
            init = "init(disabledMode:alertTitle:alertMessage:alertDismissButtonTitle:)"
        )
    )]
    pub fn with_disabled_mode_alert_title_alert_message_alert_dismiss_button_title(
        platform: Platform,
        disabled_mode: NsSharingCollaborationMode,
        alert_title: &str,
        alert_message: &str,
        alert_dismiss_button_title: &str,
    ) -> NsSharingServicePickerCollaborationModeRestriction {
        let _ = (
            disabled_mode,
            alert_title,
            alert_message,
            alert_dismiss_button_title,
        );
        platform.never()
    }

    /// `AppKit.NSSharingServicePicker.CollaborationModeRestriction.init(disabledMode:alertTitle:alertMessage:alertDismissButtonTitle:alertRecoverySuggestionButtonTitle:alertRecoverySuggestionButtonLaunch:)`.
    #[cfg_attr(
        rydshift,
        rydshift_tool::apple(
            init = "init(disabledMode:alertTitle:alertMessage:alertDismissButtonTitle:alertRecoverySuggestionButtonTitle:alertRecoverySuggestionButtonLaunch:)"
        )
    )]
    pub fn with_disabled_mode_alert_title_alert_message_alert_dismiss_button_title_alert_recovery_suggestion_button_title_alert_recovery_suggestion_button_launch(
        platform: Platform,
        disabled_mode: NsSharingCollaborationMode,
        alert_title: &str,
        alert_message: &str,
        alert_dismiss_button_title: &str,
        alert_recovery_suggestion_button_title: &str,
        alert_recovery_suggestion_button_launch_url: &Url,
    ) -> NsSharingServicePickerCollaborationModeRestriction {
        let _ = (
            disabled_mode,
            alert_title,
            alert_message,
            alert_dismiss_button_title,
            alert_recovery_suggestion_button_title,
            alert_recovery_suggestion_button_launch_url,
        );
        platform.never()
    }
}

impl NsSharingServicePickerCollaborationModeRestriction {
    /// `AppKit.NSSharingServicePicker.CollaborationModeRestriction.init(coder:)`.
    #[cfg_attr(rydshift, rydshift_tool::apple(init = "init(coder:)"))]
    pub fn with_coder(
        platform: Platform,
        coder: &NsCoder,
    ) -> Option<NsSharingServicePickerCollaborationModeRestriction> {
        let _ = coder;
        platform.never()
    }

    /// `AppKit.NSSharingServicePicker.CollaborationModeRestriction.encode(with:)`.
    #[cfg_attr(rydshift, rydshift_tool::apple(method = "encode(with:)"))]
    pub fn encode(&self, coder: &NsCoder) {
        let _ = coder;
        match self.absent {}
    }

    /// `AppKit.NSSharingServicePicker.CollaborationModeRestriction.supportsSecureCoding`.
    #[cfg_attr(
        rydshift,
        rydshift_tool::apple(static_property = "supportsSecureCoding")
    )]
    pub fn supports_secure_coding(platform: Platform) -> bool {
        platform.never()
    }
}

/// `any AppKit.NSSharingServicePickerDelegate`.
#[cfg_attr(
    rydshift,
    rydshift_tool::apple(protocol = "AppKit.NSSharingServicePickerDelegate")
)]
pub struct AnyNsSharingServicePickerDelegate {
    pub(crate) absent: Absent,
}

impl Clone for AnyNsSharingServicePickerDelegate {
    #[cfg_attr(rydshift, rydshift_tool::apple(identity))]
    fn clone(&self) -> Self {
        match self.absent {}
    }
}

impl AnyNsSharingServicePickerDelegate {
    /// Whether `other` is the same object.
    #[cfg_attr(rydshift, rydshift_tool::apple(identical))]
    pub fn identical(&self, other: &AnyNsSharingServicePickerDelegate) -> bool {
        let _ = other;
        match self.absent {}
    }
}

impl AnyNsSharingServicePickerDelegate {
    /// An object that conforms to `AppKit.NSSharingServicePickerDelegate` by `value`'s impl of `NsSharingServicePickerDelegate`, holding `value` until
    /// the platform and Rust let go of it.
    #[cfg_attr(rydshift, rydshift_tool::apple(adapt))]
    pub fn new<T: NsSharingServicePickerDelegate>(
        main: MainThread,
        value: T,
    ) -> AnyNsSharingServicePickerDelegate {
        let _ = value;
        main.never()
    }
}

/// `AppKit.NSSharingServicePickerDelegate`, which a type conforms to through an adapter: `AnyNsSharingServicePickerDelegate::new`.
#[cfg_attr(
    rydshift,
    rydshift_tool::apple(adapter = "AppKit.NSSharingServicePickerDelegate")
)]
pub trait NsSharingServicePickerDelegate: Sized + 'static {}
