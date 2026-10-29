// UIKit, the interface of iOS and Mac Catalyst.
//
// Written by `tooling/apple/` from the symbol graphs of Xcode build 17F42's SDKs:
// `pixi run generate:apple` writes it again; never edit it.

impl UiApplication {
    /// `UIKit.UIApplication.completeStateRestoration()`.
    #[cfg_attr(rydshift, rydshift_tool::apple(method = "completeStateRestoration()"))]
    pub fn complete_state_restoration(&self) {
        match self.absent {}
    }

    /// `UIKit.UIApplication.ignoreSnapshotOnNextApplicationLaunch()`.
    #[cfg_attr(
        rydshift,
        rydshift_tool::apple(method = "ignoreSnapshotOnNextApplicationLaunch()")
    )]
    pub fn ignore_snapshot_on_next_application_launch(&self) {
        match self.absent {}
    }

    /// `UIKit.UIApplication.registerObject(forStateRestoration:restorationIdentifier:)`.
    #[cfg_attr(
        rydshift,
        rydshift_tool::apple(
            static_method = "registerObject(forStateRestoration:restorationIdentifier:)"
        )
    )]
    pub fn register_object(
        main: MainThread,
        object: &AnyUiStateRestoring,
        restoration_identifier: &str,
    ) {
        let _ = (object, restoration_identifier);
        main.never()
    }

    /// `UIKit.UIApplication.didEnterBackgroundNotification`.
    #[cfg_attr(
        rydshift,
        rydshift_tool::apple(static_property = "didEnterBackgroundNotification")
    )]
    pub fn did_enter_background_notification(main: MainThread) -> NsNotificationName {
        main.never()
    }

    /// `UIKit.UIApplication.willEnterForegroundNotification`.
    #[cfg_attr(
        rydshift,
        rydshift_tool::apple(static_property = "willEnterForegroundNotification")
    )]
    pub fn will_enter_foreground_notification(main: MainThread) -> NsNotificationName {
        main.never()
    }

    /// `UIKit.UIApplication.didFinishLaunchingNotification`.
    #[cfg_attr(
        rydshift,
        rydshift_tool::apple(static_property = "didFinishLaunchingNotification")
    )]
    pub fn did_finish_launching_notification(main: MainThread) -> NsNotificationName {
        main.never()
    }

    /// `UIKit.UIApplication.didBecomeActiveNotification`.
    #[cfg_attr(
        rydshift,
        rydshift_tool::apple(static_property = "didBecomeActiveNotification")
    )]
    pub fn did_become_active_notification(main: MainThread) -> NsNotificationName {
        main.never()
    }

    /// `UIKit.UIApplication.willResignActiveNotification`.
    #[cfg_attr(
        rydshift,
        rydshift_tool::apple(static_property = "willResignActiveNotification")
    )]
    pub fn will_resign_active_notification(main: MainThread) -> NsNotificationName {
        main.never()
    }

    /// `UIKit.UIApplication.didReceiveMemoryWarningNotification`.
    #[cfg_attr(
        rydshift,
        rydshift_tool::apple(static_property = "didReceiveMemoryWarningNotification")
    )]
    pub fn did_receive_memory_warning_notification(main: MainThread) -> NsNotificationName {
        main.never()
    }

    /// `UIKit.UIApplication.willTerminateNotification`.
    #[cfg_attr(
        rydshift,
        rydshift_tool::apple(static_property = "willTerminateNotification")
    )]
    pub fn will_terminate_notification(main: MainThread) -> NsNotificationName {
        main.never()
    }
}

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
