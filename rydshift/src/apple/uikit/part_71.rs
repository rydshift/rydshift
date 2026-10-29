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
        rydshift_tool::apple(static_property = "didEnterBackgroundNotification", nonisolated)
    )]
    pub fn did_enter_background_notification(platform: Platform) -> NsNotificationName {
        platform.never()
    }

    /// `UIKit.UIApplication.willEnterForegroundNotification`.
    #[cfg_attr(
        rydshift,
        rydshift_tool::apple(static_property = "willEnterForegroundNotification", nonisolated)
    )]
    pub fn will_enter_foreground_notification(platform: Platform) -> NsNotificationName {
        platform.never()
    }

    /// `UIKit.UIApplication.didFinishLaunchingNotification`.
    #[cfg_attr(
        rydshift,
        rydshift_tool::apple(static_property = "didFinishLaunchingNotification", nonisolated)
    )]
    pub fn did_finish_launching_notification(platform: Platform) -> NsNotificationName {
        platform.never()
    }

    /// `UIKit.UIApplication.didBecomeActiveNotification`.
    #[cfg_attr(
        rydshift,
        rydshift_tool::apple(static_property = "didBecomeActiveNotification", nonisolated)
    )]
    pub fn did_become_active_notification(platform: Platform) -> NsNotificationName {
        platform.never()
    }

    /// `UIKit.UIApplication.willResignActiveNotification`.
    #[cfg_attr(
        rydshift,
        rydshift_tool::apple(static_property = "willResignActiveNotification", nonisolated)
    )]
    pub fn will_resign_active_notification(platform: Platform) -> NsNotificationName {
        platform.never()
    }

    /// `UIKit.UIApplication.didReceiveMemoryWarningNotification`.
    #[cfg_attr(
        rydshift,
        rydshift_tool::apple(static_property = "didReceiveMemoryWarningNotification", nonisolated)
    )]
    pub fn did_receive_memory_warning_notification(platform: Platform) -> NsNotificationName {
        platform.never()
    }

    /// `UIKit.UIApplication.willTerminateNotification`.
    #[cfg_attr(
        rydshift,
        rydshift_tool::apple(static_property = "willTerminateNotification", nonisolated)
    )]
    pub fn will_terminate_notification(platform: Platform) -> NsNotificationName {
        platform.never()
    }
}

impl UiApplication {
    /// `UIKit.UIApplication.significantTimeChangeNotification`.
    #[cfg_attr(
        rydshift,
        rydshift_tool::apple(static_property = "significantTimeChangeNotification", nonisolated)
    )]
    pub fn significant_time_change_notification(platform: Platform) -> NsNotificationName {
        platform.never()
    }

    /// `UIKit.UIApplication.backgroundRefreshStatusDidChangeNotification`.
    #[cfg_attr(
        rydshift,
        rydshift_tool::apple(
            static_property = "backgroundRefreshStatusDidChangeNotification",
            nonisolated
        )
    )]
    pub fn background_refresh_status_did_change_notification(
        platform: Platform,
    ) -> NsNotificationName {
        platform.never()
    }

    /// `UIKit.UIApplication.protectedDataWillBecomeUnavailableNotification`.
    #[cfg_attr(
        rydshift,
        rydshift_tool::apple(
            static_property = "protectedDataWillBecomeUnavailableNotification",
            nonisolated
        )
    )]
    pub fn protected_data_will_become_unavailable_notification(
        platform: Platform,
    ) -> NsNotificationName {
        platform.never()
    }

    /// `UIKit.UIApplication.protectedDataDidBecomeAvailableNotification`.
    #[cfg_attr(
        rydshift,
        rydshift_tool::apple(
            static_property = "protectedDataDidBecomeAvailableNotification",
            nonisolated
        )
    )]
    pub fn protected_data_did_become_available_notification(
        platform: Platform,
    ) -> NsNotificationName {
        platform.never()
    }

    /// `UIKit.UIApplication.openSettingsURLString`.
    #[cfg_attr(
        rydshift,
        rydshift_tool::apple(static_property = "openSettingsURLString", nonisolated)
    )]
    pub fn open_settings_url_string(platform: Platform) -> String {
        platform.never()
    }

    /// `UIKit.UIApplication.openDefaultApplicationsSettingsURLString`.
    #[cfg_attr(
        rydshift,
        rydshift_tool::apple(
            static_property = "openDefaultApplicationsSettingsURLString",
            nonisolated,
            available = "iOS 18.3, macCatalyst 18.3"
        )
    )]
    pub fn open_default_applications_settings_url_string(
        platform: Platform,
        since: SinceIos18_3Catalyst18_3,
    ) -> String {
        let _ = since;
        platform.never()
    }

    /// `UIKit.UIApplication.userDidTakeScreenshotNotification`.
    #[cfg_attr(
        rydshift,
        rydshift_tool::apple(static_property = "userDidTakeScreenshotNotification", nonisolated)
    )]
    pub fn user_did_take_screenshot_notification(platform: Platform) -> NsNotificationName {
        platform.never()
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
