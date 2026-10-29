// UIKit, the interface of iOS and Mac Catalyst.
//
// Written by `tooling/apple/` from the symbol graphs of Xcode build 17F42's SDKs:
// `pixi run generate:apple` writes it again; never edit it.

impl UiApplication {
    /// `UIKit.UIApplication.significantTimeChangeNotification`.
    #[cfg_attr(
        rydshift,
        rydshift_tool::apple(static_property = "significantTimeChangeNotification")
    )]
    pub fn significant_time_change_notification(main: MainThread) -> NsNotificationName {
        main.never()
    }

    /// `UIKit.UIApplication.backgroundRefreshStatusDidChangeNotification`.
    #[cfg_attr(
        rydshift,
        rydshift_tool::apple(static_property = "backgroundRefreshStatusDidChangeNotification")
    )]
    pub fn background_refresh_status_did_change_notification(
        main: MainThread,
    ) -> NsNotificationName {
        main.never()
    }

    /// `UIKit.UIApplication.protectedDataWillBecomeUnavailableNotification`.
    #[cfg_attr(
        rydshift,
        rydshift_tool::apple(static_property = "protectedDataWillBecomeUnavailableNotification")
    )]
    pub fn protected_data_will_become_unavailable_notification(
        main: MainThread,
    ) -> NsNotificationName {
        main.never()
    }

    /// `UIKit.UIApplication.protectedDataDidBecomeAvailableNotification`.
    #[cfg_attr(
        rydshift,
        rydshift_tool::apple(static_property = "protectedDataDidBecomeAvailableNotification")
    )]
    pub fn protected_data_did_become_available_notification(
        main: MainThread,
    ) -> NsNotificationName {
        main.never()
    }

    /// `UIKit.UIApplication.openSettingsURLString`.
    #[cfg_attr(
        rydshift,
        rydshift_tool::apple(static_property = "openSettingsURLString")
    )]
    pub fn open_settings_url_string(main: MainThread) -> String {
        main.never()
    }

    /// `UIKit.UIApplication.openDefaultApplicationsSettingsURLString`.
    #[cfg_attr(
        rydshift,
        rydshift_tool::apple(
            static_property = "openDefaultApplicationsSettingsURLString",
            available = "iOS 18.3, macCatalyst 18.3"
        )
    )]
    pub fn open_default_applications_settings_url_string(
        main: MainThread,
        since: SinceIos18_3Catalyst18_3,
    ) -> String {
        let _ = since;
        main.never()
    }

    /// `UIKit.UIApplication.userDidTakeScreenshotNotification`.
    #[cfg_attr(
        rydshift,
        rydshift_tool::apple(static_property = "userDidTakeScreenshotNotification")
    )]
    pub fn user_did_take_screenshot_notification(main: MainThread) -> NsNotificationName {
        main.never()
    }

    /// `UIKit.UIApplication.invalidInterfaceOrientationException`.
    #[cfg_attr(
        rydshift,
        rydshift_tool::apple(static_property = "invalidInterfaceOrientationException")
    )]
    pub fn invalid_interface_orientation_exception(main: MainThread) -> NsExceptionName {
        main.never()
    }

    /// `UIKit.UIApplication.backgroundFetchIntervalMinimum`.
    #[cfg_attr(
        rydshift,
        rydshift_tool::apple(static_property = "backgroundFetchIntervalMinimum")
    )]
    pub fn background_fetch_interval_minimum(main: MainThread) -> f64 {
        main.never()
    }

    /// `UIKit.UIApplication.backgroundFetchIntervalNever`.
    #[cfg_attr(
        rydshift,
        rydshift_tool::apple(static_property = "backgroundFetchIntervalNever")
    )]
    pub fn background_fetch_interval_never(main: MainThread) -> f64 {
        main.never()
    }
}

impl UiApplication {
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

    /// `UIKit.UIApplication.init()`.
    #[cfg_attr(rydshift, rydshift_tool::apple(init = "init()"))]
    pub fn new(main: MainThread) -> UiApplication {
        main.never()
    }
}

/// `any UIKit.UIApplicationDelegate`.
#[cfg_attr(
    rydshift,
    rydshift_tool::apple(protocol = "UIKit.UIApplicationDelegate", main_actor)
)]
pub struct AnyUiApplicationDelegate {
    pub(crate) absent: Absent,
    /// Keeps the value on the main thread, which made it.
    local: PhantomData<*const ()>,
}

impl Clone for AnyUiApplicationDelegate {
    #[cfg_attr(rydshift, rydshift_tool::apple(identity))]
    fn clone(&self) -> Self {
        let _ = self.local;
        match self.absent {}
    }
}

impl AnyUiApplicationDelegate {
    /// Whether `other` is the same object.
    #[cfg_attr(rydshift, rydshift_tool::apple(identical))]
    pub fn identical(&self, other: &AnyUiApplicationDelegate) -> bool {
        let _ = other;
        match self.absent {}
    }
}

impl AnyUiApplicationDelegate {
    /// An object that conforms to `UIKit.UIApplicationDelegate` by `value`'s impl of `UiApplicationDelegate`, holding `value` until
    /// the platform and Rust let go of it.
    #[cfg_attr(rydshift, rydshift_tool::apple(adapt))]
    pub fn new<T: UiApplicationDelegate>(main: MainThread, value: T) -> AnyUiApplicationDelegate {
        let _ = value;
        main.never()
    }
}
