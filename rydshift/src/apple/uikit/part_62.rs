// UIKit, the interface of iOS and Mac Catalyst.
//
// Written by `tooling/apple/` from the symbol graphs of Xcode build 17F42's SDKs:
// `pixi run generate:apple` writes it again; never edit it.

impl UiApplication {
    /// `UIKit.UIApplication.sendEvent(_:)`.
    #[cfg_attr(rydshift, rydshift_tool::apple(method = "sendEvent(_:)"))]
    pub fn send_event(&self, event: &UiEvent) {
        let _ = event;
        match self.absent {}
    }

    /// `UIKit.UIApplication.supportedInterfaceOrientations(for:)`.
    #[cfg_attr(
        rydshift,
        rydshift_tool::apple(method = "supportedInterfaceOrientations(for:)")
    )]
    pub fn supported_interface_orientations(
        &self,
        window: Option<&UiWindow>,
    ) -> UiInterfaceOrientationMask {
        let _ = window;
        match self.absent {}
    }

    /// `UIKit.UIApplication.applicationSupportsShakeToEdit`.
    #[cfg_attr(
        rydshift,
        rydshift_tool::apple(property = "applicationSupportsShakeToEdit")
    )]
    pub fn application_supports_shake_to_edit(&self) -> bool {
        match self.absent {}
    }

    /// Sets `UIKit.UIApplication.applicationSupportsShakeToEdit`.
    #[cfg_attr(
        rydshift,
        rydshift_tool::apple(property = "applicationSupportsShakeToEdit", set)
    )]
    pub fn set_application_supports_shake_to_edit(&self, value: bool) {
        let _ = value;
        match self.absent {}
    }

    /// `UIKit.UIApplication.applicationState`.
    #[cfg_attr(rydshift, rydshift_tool::apple(property = "applicationState"))]
    pub fn application_state(&self) -> UiApplicationState {
        match self.absent {}
    }

    /// `UIKit.UIApplication.backgroundTimeRemaining`.
    #[cfg_attr(rydshift, rydshift_tool::apple(property = "backgroundTimeRemaining"))]
    pub fn background_time_remaining(&self) -> f64 {
        match self.absent {}
    }

    /// `UIKit.UIApplication.endBackgroundTask(_:)`.
    #[cfg_attr(rydshift, rydshift_tool::apple(method = "endBackgroundTask(_:)"))]
    pub fn end_background_task(&self, identifier: &UiBackgroundTaskIdentifier) {
        let _ = identifier;
        match self.absent {}
    }

    /// `UIKit.UIApplication.backgroundRefreshStatus`.
    #[cfg_attr(rydshift, rydshift_tool::apple(property = "backgroundRefreshStatus"))]
    pub fn background_refresh_status(&self) -> UiBackgroundRefreshStatus {
        match self.absent {}
    }

    /// `UIKit.UIApplication.isProtectedDataAvailable`.
    #[cfg_attr(rydshift, rydshift_tool::apple(property = "isProtectedDataAvailable"))]
    pub fn is_protected_data_available(&self) -> bool {
        match self.absent {}
    }

    /// `UIKit.UIApplication.userInterfaceLayoutDirection`.
    #[cfg_attr(
        rydshift,
        rydshift_tool::apple(property = "userInterfaceLayoutDirection")
    )]
    pub fn user_interface_layout_direction(&self) -> UiUserInterfaceLayoutDirection {
        match self.absent {}
    }
}

impl UiApplication {
    /// `UIKit.UIApplication.preferredContentSizeCategory`.
    #[cfg_attr(
        rydshift,
        rydshift_tool::apple(property = "preferredContentSizeCategory")
    )]
    pub fn preferred_content_size_category(&self) -> UiContentSizeCategory {
        match self.absent {}
    }

    /// `UIKit.UIApplication.supportsMultipleScenes`.
    #[cfg_attr(rydshift, rydshift_tool::apple(property = "supportsMultipleScenes"))]
    pub fn supports_multiple_scenes(&self) -> bool {
        match self.absent {}
    }

    /// `UIKit.UIApplication.requestSceneSessionRefresh(_:)`.
    #[cfg_attr(
        rydshift,
        rydshift_tool::apple(method = "requestSceneSessionRefresh(_:)")
    )]
    pub fn request_scene_session_refresh(&self, scene_session: &UiSceneSession) {
        let _ = scene_session;
        match self.absent {}
    }

    /// `UIKit.UIApplication.registerForRemoteNotifications()`.
    #[cfg_attr(
        rydshift,
        rydshift_tool::apple(method = "registerForRemoteNotifications()")
    )]
    pub fn register_for_remote_notifications(&self) {
        match self.absent {}
    }

    /// `UIKit.UIApplication.unregisterForRemoteNotifications()`.
    #[cfg_attr(
        rydshift,
        rydshift_tool::apple(method = "unregisterForRemoteNotifications()")
    )]
    pub fn unregister_for_remote_notifications(&self) {
        match self.absent {}
    }

    /// `UIKit.UIApplication.isRegisteredForRemoteNotifications`.
    #[cfg_attr(
        rydshift,
        rydshift_tool::apple(property = "isRegisteredForRemoteNotifications")
    )]
    pub fn is_registered_for_remote_notifications(&self) -> bool {
        match self.absent {}
    }

    /// `UIKit.UIApplication.beginReceivingRemoteControlEvents()`.
    #[cfg_attr(
        rydshift,
        rydshift_tool::apple(method = "beginReceivingRemoteControlEvents()")
    )]
    pub fn begin_receiving_remote_control_events(&self) {
        match self.absent {}
    }

    /// `UIKit.UIApplication.endReceivingRemoteControlEvents()`.
    #[cfg_attr(
        rydshift,
        rydshift_tool::apple(method = "endReceivingRemoteControlEvents()")
    )]
    pub fn end_receiving_remote_control_events(&self) {
        match self.absent {}
    }

    /// `UIKit.UIApplication.shortcutItems`.
    #[cfg_attr(rydshift, rydshift_tool::apple(property = "shortcutItems"))]
    pub fn shortcut_items(&self) -> Option<Vec<UiApplicationShortcutItem>> {
        match self.absent {}
    }

    /// Sets `UIKit.UIApplication.shortcutItems`.
    #[cfg_attr(rydshift, rydshift_tool::apple(property = "shortcutItems", set))]
    pub fn set_shortcut_items(&self, value: Option<&[&UiApplicationShortcutItem]>) {
        let _ = value;
        match self.absent {}
    }
}

impl UiApplication {
    /// `UIKit.UIApplication.supportsAlternateIcons`.
    #[cfg_attr(rydshift, rydshift_tool::apple(property = "supportsAlternateIcons"))]
    pub fn supports_alternate_icons(&self) -> bool {
        match self.absent {}
    }

    /// `UIKit.UIApplication.alternateIconName`.
    #[cfg_attr(rydshift, rydshift_tool::apple(property = "alternateIconName"))]
    pub fn alternate_icon_name(&self) -> Option<String> {
        match self.absent {}
    }

    /// `UIKit.UIApplication.extendStateRestoration()`.
    #[cfg_attr(rydshift, rydshift_tool::apple(method = "extendStateRestoration()"))]
    pub fn extend_state_restoration(&self) {
        match self.absent {}
    }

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
}
