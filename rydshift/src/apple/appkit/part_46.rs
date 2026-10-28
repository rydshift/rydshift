// AppKit, the Mac's interface.
//
// Written by `tooling/apple/` from the symbol graphs of Xcode build 17F42's SDKs:
// `pixi run generate:apple` writes it again; never edit it.

impl NsApplication {
    /// `AppKit.NSApplication.disableRelaunchOnLogin()`.
    #[cfg_attr(rydshift, rydshift_tool::apple(method = "disableRelaunchOnLogin()"))]
    pub fn disable_relaunch_on_login(&self) {
        match self.absent {}
    }

    /// `AppKit.NSApplication.enableRelaunchOnLogin()`.
    #[cfg_attr(rydshift, rydshift_tool::apple(method = "enableRelaunchOnLogin()"))]
    pub fn enable_relaunch_on_login(&self) {
        match self.absent {}
    }

    /// `AppKit.NSApplication.registerForRemoteNotifications()`.
    #[cfg_attr(
        rydshift,
        rydshift_tool::apple(method = "registerForRemoteNotifications()")
    )]
    pub fn register_for_remote_notifications(&self) {
        match self.absent {}
    }

    /// `AppKit.NSApplication.unregisterForRemoteNotifications()`.
    #[cfg_attr(
        rydshift,
        rydshift_tool::apple(method = "unregisterForRemoteNotifications()")
    )]
    pub fn unregister_for_remote_notifications(&self) {
        match self.absent {}
    }

    /// `AppKit.NSApplication.isRegisteredForRemoteNotifications`.
    #[cfg_attr(
        rydshift,
        rydshift_tool::apple(property = "isRegisteredForRemoteNotifications")
    )]
    pub fn is_registered_for_remote_notifications(&self) -> bool {
        match self.absent {}
    }

    /// `AppKit.NSApplication.registerForRemoteNotifications(matching:)`.
    #[cfg_attr(
        rydshift,
        rydshift_tool::apple(method = "registerForRemoteNotifications(matching:)")
    )]
    pub fn register_for_remote_notifications_matching(
        &self,
        types: NsApplicationRemoteNotificationType,
    ) {
        let _ = types;
        match self.absent {}
    }

    /// `AppKit.NSApplication.enabledRemoteNotificationTypes`.
    #[cfg_attr(
        rydshift,
        rydshift_tool::apple(property = "enabledRemoteNotificationTypes")
    )]
    pub fn enabled_remote_notification_types(&self) -> NsApplicationRemoteNotificationType {
        match self.absent {}
    }

    /// `AppKit.NSApplication.didBecomeActiveNotification`.
    #[cfg_attr(
        rydshift,
        rydshift_tool::apple(static_property = "didBecomeActiveNotification")
    )]
    pub fn did_become_active_notification(main: MainThread) -> NsNotificationName {
        main.never()
    }

    /// `AppKit.NSApplication.didHideNotification`.
    #[cfg_attr(
        rydshift,
        rydshift_tool::apple(static_property = "didHideNotification")
    )]
    pub fn did_hide_notification(main: MainThread) -> NsNotificationName {
        main.never()
    }

    /// `AppKit.NSApplication.didFinishLaunchingNotification`.
    #[cfg_attr(
        rydshift,
        rydshift_tool::apple(static_property = "didFinishLaunchingNotification")
    )]
    pub fn did_finish_launching_notification(main: MainThread) -> NsNotificationName {
        main.never()
    }
}

impl NsApplication {
    /// `AppKit.NSApplication.didResignActiveNotification`.
    #[cfg_attr(
        rydshift,
        rydshift_tool::apple(static_property = "didResignActiveNotification")
    )]
    pub fn did_resign_active_notification(main: MainThread) -> NsNotificationName {
        main.never()
    }

    /// `AppKit.NSApplication.didUnhideNotification`.
    #[cfg_attr(
        rydshift,
        rydshift_tool::apple(static_property = "didUnhideNotification")
    )]
    pub fn did_unhide_notification(main: MainThread) -> NsNotificationName {
        main.never()
    }

    /// `AppKit.NSApplication.didUpdateNotification`.
    #[cfg_attr(
        rydshift,
        rydshift_tool::apple(static_property = "didUpdateNotification")
    )]
    pub fn did_update_notification(main: MainThread) -> NsNotificationName {
        main.never()
    }

    /// `AppKit.NSApplication.willBecomeActiveNotification`.
    #[cfg_attr(
        rydshift,
        rydshift_tool::apple(static_property = "willBecomeActiveNotification")
    )]
    pub fn will_become_active_notification(main: MainThread) -> NsNotificationName {
        main.never()
    }

    /// `AppKit.NSApplication.willHideNotification`.
    #[cfg_attr(
        rydshift,
        rydshift_tool::apple(static_property = "willHideNotification")
    )]
    pub fn will_hide_notification(main: MainThread) -> NsNotificationName {
        main.never()
    }

    /// `AppKit.NSApplication.willFinishLaunchingNotification`.
    #[cfg_attr(
        rydshift,
        rydshift_tool::apple(static_property = "willFinishLaunchingNotification")
    )]
    pub fn will_finish_launching_notification(main: MainThread) -> NsNotificationName {
        main.never()
    }

    /// `AppKit.NSApplication.willResignActiveNotification`.
    #[cfg_attr(
        rydshift,
        rydshift_tool::apple(static_property = "willResignActiveNotification")
    )]
    pub fn will_resign_active_notification(main: MainThread) -> NsNotificationName {
        main.never()
    }

    /// `AppKit.NSApplication.willUnhideNotification`.
    #[cfg_attr(
        rydshift,
        rydshift_tool::apple(static_property = "willUnhideNotification")
    )]
    pub fn will_unhide_notification(main: MainThread) -> NsNotificationName {
        main.never()
    }

    /// `AppKit.NSApplication.willUpdateNotification`.
    #[cfg_attr(
        rydshift,
        rydshift_tool::apple(static_property = "willUpdateNotification")
    )]
    pub fn will_update_notification(main: MainThread) -> NsNotificationName {
        main.never()
    }

    /// `AppKit.NSApplication.willTerminateNotification`.
    #[cfg_attr(
        rydshift,
        rydshift_tool::apple(static_property = "willTerminateNotification")
    )]
    pub fn will_terminate_notification(main: MainThread) -> NsNotificationName {
        main.never()
    }
}

impl NsApplication {
    /// `AppKit.NSApplication.didChangeScreenParametersNotification`.
    #[cfg_attr(
        rydshift,
        rydshift_tool::apple(static_property = "didChangeScreenParametersNotification")
    )]
    pub fn did_change_screen_parameters_notification(main: MainThread) -> NsNotificationName {
        main.never()
    }

    /// `AppKit.NSApplication.launchIsDefaultUserInfoKey`.
    #[cfg_attr(
        rydshift,
        rydshift_tool::apple(static_property = "launchIsDefaultUserInfoKey")
    )]
    pub fn launch_is_default_user_info_key(main: MainThread) -> String {
        main.never()
    }

    /// `AppKit.NSApplication.launchUserNotificationUserInfoKey`.
    #[cfg_attr(
        rydshift,
        rydshift_tool::apple(static_property = "launchUserNotificationUserInfoKey")
    )]
    pub fn launch_user_notification_user_info_key(main: MainThread) -> String {
        main.never()
    }

    /// `AppKit.NSApplication.didChangeOcclusionStateNotification`.
    #[cfg_attr(
        rydshift,
        rydshift_tool::apple(static_property = "didChangeOcclusionStateNotification")
    )]
    pub fn did_change_occlusion_state_notification(main: MainThread) -> NsNotificationName {
        main.never()
    }

    /// `AppKit.NSApplication.updateWindowsRunLoopOrdering`.
    #[cfg_attr(
        rydshift,
        rydshift_tool::apple(static_property = "updateWindowsRunLoopOrdering")
    )]
    pub fn update_windows_run_loop_ordering(main: MainThread) -> isize {
        main.never()
    }

    /// `AppKit.NSApplication.extendStateRestoration()`.
    #[cfg_attr(rydshift, rydshift_tool::apple(method = "extendStateRestoration()"))]
    pub fn extend_state_restoration(&self) {
        match self.absent {}
    }

    /// `AppKit.NSApplication.completeStateRestoration()`.
    #[cfg_attr(rydshift, rydshift_tool::apple(method = "completeStateRestoration()"))]
    pub fn complete_state_restoration(&self) {
        match self.absent {}
    }

    /// `AppKit.NSApplication.didFinishRestoringWindowsNotification`.
    #[cfg_attr(
        rydshift,
        rydshift_tool::apple(static_property = "didFinishRestoringWindowsNotification")
    )]
    pub fn did_finish_restoring_windows_notification(main: MainThread) -> NsNotificationName {
        main.never()
    }

    /// `AppKit.NSApplication.orderFrontColorPanel(_:)`.
    #[cfg_attr(rydshift, rydshift_tool::apple(method = "orderFrontColorPanel(_:)"))]
    pub fn order_front_color_panel(&self, sender: Option<&NsObject>) {
        let _ = sender;
        match self.absent {}
    }

    /// `AppKit.NSApplication.registerUserInterfaceItemSearchHandler(_:)`.
    #[cfg_attr(
        rydshift,
        rydshift_tool::apple(method = "registerUserInterfaceItemSearchHandler(_:)")
    )]
    pub fn register_user_interface_item_search_handler(
        &self,
        handler: &AnyNsUserInterfaceItemSearching,
    ) {
        let _ = handler;
        match self.absent {}
    }
}
