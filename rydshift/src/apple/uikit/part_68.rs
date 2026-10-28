// UIKit, the interface of iOS and Mac Catalyst.
//
// Written by `tooling/apple/` from the symbol graphs of Xcode build 17F42's SDKs:
// `pixi run generate:apple` writes it again; never edit it.

impl UiAlertViewStyle {
    /// `UIKit.UIAlertViewStyle.default`.
    pub const DEFAULT: UiAlertViewStyle = UiAlertViewStyle(0);

    /// `UIKit.UIAlertViewStyle.secureTextInput`.
    pub const SECURE_TEXT_INPUT: UiAlertViewStyle = UiAlertViewStyle(1);

    /// `UIKit.UIAlertViewStyle.plainTextInput`.
    pub const PLAIN_TEXT_INPUT: UiAlertViewStyle = UiAlertViewStyle(2);

    /// `UIKit.UIAlertViewStyle.loginAndPasswordInput`.
    pub const LOGIN_AND_PASSWORD_INPUT: UiAlertViewStyle = UiAlertViewStyle(3);
}

/// `any UIKit.UIAppearance`.
#[cfg_attr(
    rydshift,
    rydshift_tool::apple(protocol = "UIKit.UIAppearance", main_actor)
)]
pub struct AnyUiAppearance {
    pub(crate) absent: Absent,
    /// Keeps the value on the main thread, which made it.
    local: PhantomData<*const ()>,
}

impl Clone for AnyUiAppearance {
    #[cfg_attr(rydshift, rydshift_tool::apple(identity))]
    fn clone(&self) -> Self {
        let _ = self.local;
        match self.absent {}
    }
}

impl AnyUiAppearance {
    /// Whether `other` is the same object.
    #[cfg_attr(rydshift, rydshift_tool::apple(identical))]
    pub fn identical(&self, other: &AnyUiAppearance) -> bool {
        let _ = other;
        match self.absent {}
    }
}

/// `any UIKit.UIAppearanceContainer`.
#[cfg_attr(
    rydshift,
    rydshift_tool::apple(protocol = "UIKit.UIAppearanceContainer", main_actor)
)]
pub struct AnyUiAppearanceContainer {
    pub(crate) absent: Absent,
    /// Keeps the value on the main thread, which made it.
    local: PhantomData<*const ()>,
}

impl Clone for AnyUiAppearanceContainer {
    #[cfg_attr(rydshift, rydshift_tool::apple(identity))]
    fn clone(&self) -> Self {
        let _ = self.local;
        match self.absent {}
    }
}

impl AnyUiAppearanceContainer {
    /// Whether `other` is the same object.
    #[cfg_attr(rydshift, rydshift_tool::apple(identical))]
    pub fn identical(&self, other: &AnyUiAppearanceContainer) -> bool {
        let _ = other;
        match self.absent {}
    }
}

impl AnyUiAppearanceContainer {
    /// An object that conforms to `UIKit.UIAppearanceContainer` by `value`'s impl of `UiAppearanceContainer`, holding `value` until
    /// the platform and Rust let go of it.
    #[cfg_attr(rydshift, rydshift_tool::apple(adapt))]
    pub fn new<T: UiAppearanceContainer>(main: MainThread, value: T) -> AnyUiAppearanceContainer {
        let _ = value;
        main.never()
    }
}

/// `UIKit.UIAppearanceContainer`, which a type conforms to through an adapter: `AnyUiAppearanceContainer::new`.
#[cfg_attr(
    rydshift,
    rydshift_tool::apple(adapter = "UIKit.UIAppearanceContainer")
)]
pub trait UiAppearanceContainer: Sized + 'static {}

/// `UIKit.UIApplication`.
#[cfg_attr(
    rydshift,
    rydshift_tool::apple(class = "UIKit.UIApplication", main_actor)
)]
pub struct UiApplication {
    pub(crate) absent: Absent,
    /// Keeps the value on the main thread, which made it.
    local: PhantomData<*const ()>,
}

impl Clone for UiApplication {
    #[cfg_attr(rydshift, rydshift_tool::apple(identity))]
    fn clone(&self) -> Self {
        let _ = self.local;
        match self.absent {}
    }
}

impl UiApplication {
    /// The value as a `UIKit.UIResponder`, a class it descends from.
    #[cfg_attr(rydshift, rydshift_tool::apple(upcast))]
    pub fn as_ui_responder(&self) -> UiResponder {
        match self.absent {}
    }

    /// The value as a `ObjectiveC.NSObject`, a class it descends from.
    #[cfg_attr(rydshift, rydshift_tool::apple(upcast))]
    pub fn as_ns_object(&self) -> NsObject {
        match self.absent {}
    }

    /// The value, where `object` is a `UIKit.UIApplication`.
    #[cfg_attr(rydshift, rydshift_tool::apple(downcast))]
    pub fn downcast(object: &NsObject) -> Option<UiApplication> {
        let _ = object;
        None
    }

    /// Whether `other` is the same object.
    #[cfg_attr(rydshift, rydshift_tool::apple(identical))]
    pub fn identical(&self, other: &UiApplication) -> bool {
        let _ = other;
        match self.absent {}
    }
}

impl UiApplication {
    /// `UIKit.UIApplication.openNotificationSettingsURLString`.
    #[cfg_attr(
        rydshift,
        rydshift_tool::apple(static_property = "openNotificationSettingsURLString")
    )]
    pub fn open_notification_settings_url_string(main: MainThread) -> String {
        main.never()
    }

    /// `UIKit.UIApplication.stateRestorationViewControllerStoryboardKey`.
    #[cfg_attr(
        rydshift,
        rydshift_tool::apple(static_property = "stateRestorationViewControllerStoryboardKey")
    )]
    pub fn state_restoration_view_controller_storyboard_key(main: MainThread) -> String {
        main.never()
    }

    /// `UIKit.UIApplication.stateRestorationBundleVersionKey`.
    #[cfg_attr(
        rydshift,
        rydshift_tool::apple(static_property = "stateRestorationBundleVersionKey")
    )]
    pub fn state_restoration_bundle_version_key(main: MainThread) -> String {
        main.never()
    }

    /// `UIKit.UIApplication.stateRestorationUserInterfaceIdiomKey`.
    #[cfg_attr(
        rydshift,
        rydshift_tool::apple(static_property = "stateRestorationUserInterfaceIdiomKey")
    )]
    pub fn state_restoration_user_interface_idiom_key(main: MainThread) -> String {
        main.never()
    }

    /// `UIKit.UIApplication.stateRestorationTimestampKey`.
    #[cfg_attr(
        rydshift,
        rydshift_tool::apple(static_property = "stateRestorationTimestampKey")
    )]
    pub fn state_restoration_timestamp_key(main: MainThread) -> String {
        main.never()
    }

    /// `UIKit.UIApplication.stateRestorationSystemVersionKey`.
    #[cfg_attr(
        rydshift,
        rydshift_tool::apple(static_property = "stateRestorationSystemVersionKey")
    )]
    pub fn state_restoration_system_version_key(main: MainThread) -> String {
        main.never()
    }

    /// `UIKit.UIApplication.shared`.
    #[cfg_attr(rydshift, rydshift_tool::apple(static_property = "shared"))]
    pub fn shared(main: MainThread) -> UiApplication {
        main.never()
    }

    /// `UIKit.UIApplication.delegate`.
    #[cfg_attr(rydshift, rydshift_tool::apple(property = "delegate"))]
    pub fn delegate(&self) -> Option<AnyUiApplicationDelegate> {
        match self.absent {}
    }

    /// Sets `UIKit.UIApplication.delegate`.
    #[cfg_attr(rydshift, rydshift_tool::apple(property = "delegate", set))]
    pub fn set_delegate(&self, value: Option<&AnyUiApplicationDelegate>) {
        let _ = value;
        match self.absent {}
    }

    /// `UIKit.UIApplication.isIdleTimerDisabled`.
    #[cfg_attr(rydshift, rydshift_tool::apple(property = "isIdleTimerDisabled"))]
    pub fn is_idle_timer_disabled(&self) -> bool {
        match self.absent {}
    }
}
