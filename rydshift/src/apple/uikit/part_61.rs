// UIKit, the interface of iOS and Mac Catalyst.
//
// Written by `tooling/apple/` from the symbol graphs of Xcode build 17F42's SDKs:
// `pixi run generate:apple` writes it again; never edit it.

impl UiAlertController {
    /// `UIKit.UIAlertController.preferredStyle`.
    #[cfg_attr(rydshift, rydshift_tool::apple(property = "preferredStyle"))]
    pub fn preferred_style(&self) -> UiAlertControllerStyle {
        match self.absent {}
    }

    /// `UIKit.UIAlertController.severity`.
    #[cfg_attr(rydshift, rydshift_tool::apple(property = "severity"))]
    pub fn severity(&self) -> UiAlertControllerSeverity {
        match self.absent {}
    }

    /// Sets `UIKit.UIAlertController.severity`.
    #[cfg_attr(rydshift, rydshift_tool::apple(property = "severity", set))]
    pub fn set_severity(&self, value: UiAlertControllerSeverity) {
        let _ = value;
        match self.absent {}
    }

    /// `UIKit.UIAlertController.init(nibName:bundle:)`.
    #[cfg_attr(rydshift, rydshift_tool::apple(init = "init(nibName:bundle:)"))]
    pub fn with_nib_name_bundle(
        main: MainThread,
        nib_name_or_nil: Option<&str>,
        nib_bundle_or_nil: Option<&Bundle>,
    ) -> UiAlertController {
        let _ = (nib_name_or_nil, nib_bundle_or_nil);
        main.never()
    }

    /// `UIKit.UIAlertController.init(coder:)`.
    #[cfg_attr(rydshift, rydshift_tool::apple(init = "init(coder:)"))]
    pub fn with_coder(main: MainThread, coder: &NsCoder) -> Option<UiAlertController> {
        let _ = coder;
        main.never()
    }

    /// `UIKit.UIAlertController.init()`.
    #[cfg_attr(rydshift, rydshift_tool::apple(init = "init()"))]
    pub fn new(main: MainThread) -> UiAlertController {
        main.never()
    }

    /// `UIKit.UIAlertController.isSpringLoaded`.
    #[cfg_attr(rydshift, rydshift_tool::apple(property = "isSpringLoaded"))]
    pub fn is_spring_loaded(&self) -> bool {
        match self.absent {}
    }

    /// Sets `UIKit.UIAlertController.isSpringLoaded`.
    #[cfg_attr(rydshift, rydshift_tool::apple(property = "isSpringLoaded", set))]
    pub fn set_is_spring_loaded(&self, value: bool) {
        let _ = value;
        match self.absent {}
    }
}

/// `UIKit.UIAlertControllerSeverity`.
#[cfg_attr(
    rydshift,
    rydshift_tool::apple(cases = "UIKit.UIAlertControllerSeverity")
)]
#[derive(Clone, Copy, PartialEq, Eq, Hash, Debug)]
pub enum UiAlertControllerSeverity {
    #[cfg_attr(rydshift, rydshift_tool::apple(case = "default"))]
    Default,
    #[cfg_attr(rydshift, rydshift_tool::apple(case = "critical"))]
    Critical,
}

/// `UIKit.UIAlertController.Style`.
#[cfg_attr(
    rydshift,
    rydshift_tool::apple(cases = "UIKit.UIAlertController.Style")
)]
#[derive(Clone, Copy, PartialEq, Eq, Hash, Debug)]
pub enum UiAlertControllerStyle {
    #[cfg_attr(rydshift, rydshift_tool::apple(case = "actionSheet"))]
    ActionSheet,
    #[cfg_attr(rydshift, rydshift_tool::apple(case = "alert"))]
    Alert,
}

/// `UIKit.UIAlertViewStyle`.
#[cfg_attr(rydshift, rydshift_tool::apple(cases = "UIKit.UIAlertViewStyle"))]
#[derive(Clone, Copy, PartialEq, Eq, Hash, Debug)]
pub enum UiAlertViewStyle {
    #[cfg_attr(rydshift, rydshift_tool::apple(case = "default"))]
    Default,
    #[cfg_attr(rydshift, rydshift_tool::apple(case = "secureTextInput"))]
    SecureTextInput,
    #[cfg_attr(rydshift, rydshift_tool::apple(case = "plainTextInput"))]
    PlainTextInput,
    #[cfg_attr(rydshift, rydshift_tool::apple(case = "loginAndPasswordInput"))]
    LoginAndPasswordInput,
}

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

    /// `UIKit.UIApplication.isIdleTimerDisabled`.
    #[cfg_attr(rydshift, rydshift_tool::apple(property = "isIdleTimerDisabled"))]
    pub fn is_idle_timer_disabled(&self) -> bool {
        match self.absent {}
    }

    /// Sets `UIKit.UIApplication.isIdleTimerDisabled`.
    #[cfg_attr(rydshift, rydshift_tool::apple(property = "isIdleTimerDisabled", set))]
    pub fn set_is_idle_timer_disabled(&self, value: bool) {
        let _ = value;
        match self.absent {}
    }

    /// `UIKit.UIApplication.canOpenURL(_:)`.
    #[cfg_attr(rydshift, rydshift_tool::apple(method = "canOpenURL(_:)"))]
    pub fn can_open_url(&self, url: &Url) -> bool {
        let _ = url;
        match self.absent {}
    }
}
