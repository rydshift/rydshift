// UIKit, the interface of iOS and Mac Catalyst.
//
// Written by `tooling/apple/` from the symbol graphs of Xcode build 17F42's SDKs:
// `pixi run generate:apple` writes it again; never edit it.

/// `any UIKit.UITextInputDelegate`.
#[cfg_attr(
    rydshift,
    rydshift_tool::apple(protocol = "UIKit.UITextInputDelegate", main_actor)
)]
pub struct AnyUiTextInputDelegate {
    pub(crate) absent: Absent,
    /// Keeps the value on the main thread, which made it.
    local: PhantomData<*const ()>,
}

impl Clone for AnyUiTextInputDelegate {
    #[cfg_attr(rydshift, rydshift_tool::apple(identity))]
    fn clone(&self) -> Self {
        let _ = self.local;
        match self.absent {}
    }
}

impl AnyUiTextInputDelegate {
    /// Whether `other` is the same object.
    #[cfg_attr(rydshift, rydshift_tool::apple(identical))]
    pub fn identical(&self, other: &AnyUiTextInputDelegate) -> bool {
        let _ = other;
        match self.absent {}
    }
}

/// `UIKit.UITextInputMode`.
#[cfg_attr(
    rydshift,
    rydshift_tool::apple(class = "UIKit.UITextInputMode", main_actor)
)]
pub struct UiTextInputMode {
    pub(crate) absent: Absent,
    /// Keeps the value on the main thread, which made it.
    local: PhantomData<*const ()>,
}

impl Clone for UiTextInputMode {
    #[cfg_attr(rydshift, rydshift_tool::apple(identity))]
    fn clone(&self) -> Self {
        let _ = self.local;
        match self.absent {}
    }
}

impl UiTextInputMode {
    /// The value as a `ObjectiveC.NSObject`, a class it descends from.
    #[cfg_attr(rydshift, rydshift_tool::apple(upcast))]
    pub fn as_ns_object(&self) -> NsObject {
        match self.absent {}
    }

    /// The value, where `object` is a `UIKit.UITextInputMode`.
    #[cfg_attr(rydshift, rydshift_tool::apple(downcast))]
    pub fn downcast(object: &NsObject) -> Option<UiTextInputMode> {
        let _ = object;
        None
    }

    /// Whether `other` is the same object.
    #[cfg_attr(rydshift, rydshift_tool::apple(identical))]
    pub fn identical(&self, other: &UiTextInputMode) -> bool {
        let _ = other;
        match self.absent {}
    }
}

impl UiTextInputMode {
    /// `UIKit.UITextInputMode.primaryLanguage`.
    #[cfg_attr(rydshift, rydshift_tool::apple(property = "primaryLanguage"))]
    pub fn primary_language(&self) -> Option<String> {
        match self.absent {}
    }

    /// `UIKit.UITextInputMode.activeInputModes`.
    #[cfg_attr(rydshift, rydshift_tool::apple(static_property = "activeInputModes"))]
    pub fn active_input_modes(main: MainThread) -> Vec<UiTextInputMode> {
        main.never()
    }

    /// `UIKit.UITextInputMode.init(coder:)`.
    #[cfg_attr(rydshift, rydshift_tool::apple(init = "init(coder:)"))]
    pub fn with_coder(main: MainThread, coder: &NsCoder) -> Option<UiTextInputMode> {
        let _ = coder;
        main.never()
    }

    /// `UIKit.UITextInputMode.currentInputModeDidChangeNotification`.
    #[cfg_attr(
        rydshift,
        rydshift_tool::apple(static_property = "currentInputModeDidChangeNotification")
    )]
    pub fn current_input_mode_did_change_notification(main: MainThread) -> NsNotificationName {
        main.never()
    }

    /// `UIKit.UITextInputMode.init()`.
    #[cfg_attr(rydshift, rydshift_tool::apple(init = "init()"))]
    pub fn new(main: MainThread) -> UiTextInputMode {
        main.never()
    }

    /// `UIKit.UITextInputMode.encode(with:)`.
    #[cfg_attr(rydshift, rydshift_tool::apple(method = "encode(with:)"))]
    pub fn encode(&self, coder: &NsCoder) {
        let _ = coder;
        match self.absent {}
    }

    /// `UIKit.UITextInputMode.supportsSecureCoding`.
    #[cfg_attr(
        rydshift,
        rydshift_tool::apple(static_property = "supportsSecureCoding")
    )]
    pub fn supports_secure_coding(main: MainThread) -> bool {
        main.never()
    }
}

/// `UIKit.UITextInputPasswordRules`.
#[cfg_attr(
    rydshift,
    rydshift_tool::apple(class = "UIKit.UITextInputPasswordRules", main_actor)
)]
pub struct UiTextInputPasswordRules {
    pub(crate) absent: Absent,
    /// Keeps the value on the main thread, which made it.
    local: PhantomData<*const ()>,
}

impl Clone for UiTextInputPasswordRules {
    #[cfg_attr(rydshift, rydshift_tool::apple(identity))]
    fn clone(&self) -> Self {
        let _ = self.local;
        match self.absent {}
    }
}

impl UiTextInputPasswordRules {
    /// The value as a `ObjectiveC.NSObject`, a class it descends from.
    #[cfg_attr(rydshift, rydshift_tool::apple(upcast))]
    pub fn as_ns_object(&self) -> NsObject {
        match self.absent {}
    }

    /// The value, where `object` is a `UIKit.UITextInputPasswordRules`.
    #[cfg_attr(rydshift, rydshift_tool::apple(downcast))]
    pub fn downcast(object: &NsObject) -> Option<UiTextInputPasswordRules> {
        let _ = object;
        None
    }

    /// Whether `other` is the same object.
    #[cfg_attr(rydshift, rydshift_tool::apple(identical))]
    pub fn identical(&self, other: &UiTextInputPasswordRules) -> bool {
        let _ = other;
        match self.absent {}
    }
}

impl UiTextInputPasswordRules {
    /// `UIKit.UITextInputPasswordRules.passwordRulesDescriptor`.
    #[cfg_attr(rydshift, rydshift_tool::apple(property = "passwordRulesDescriptor"))]
    pub fn password_rules_descriptor(&self) -> String {
        match self.absent {}
    }

    /// `UIKit.UITextInputPasswordRules.init(descriptor:)`.
    #[cfg_attr(rydshift, rydshift_tool::apple(init = "init(descriptor:)"))]
    pub fn with_descriptor(
        main: MainThread,
        password_rules_descriptor: &str,
    ) -> UiTextInputPasswordRules {
        let _ = password_rules_descriptor;
        main.never()
    }

    /// `UIKit.UITextInputPasswordRules.init(coder:)`.
    #[cfg_attr(rydshift, rydshift_tool::apple(init = "init(coder:)"))]
    pub fn with_coder(main: MainThread, coder: &NsCoder) -> Option<UiTextInputPasswordRules> {
        let _ = coder;
        main.never()
    }

    /// `UIKit.UITextInputPasswordRules.init()`.
    #[cfg_attr(rydshift, rydshift_tool::apple(init = "init()"))]
    pub fn new(main: MainThread) -> UiTextInputPasswordRules {
        main.never()
    }

    /// `UIKit.UITextInputPasswordRules.encode(with:)`.
    #[cfg_attr(rydshift, rydshift_tool::apple(method = "encode(with:)"))]
    pub fn encode(&self, coder: &NsCoder) {
        let _ = coder;
        match self.absent {}
    }

    /// `UIKit.UITextInputPasswordRules.supportsSecureCoding`.
    #[cfg_attr(
        rydshift,
        rydshift_tool::apple(static_property = "supportsSecureCoding")
    )]
    pub fn supports_secure_coding(main: MainThread) -> bool {
        main.never()
    }
}
