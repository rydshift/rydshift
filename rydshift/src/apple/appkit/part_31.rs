// AppKit, the Mac's interface.
//
// Written by `tooling/apple/` from the symbol graphs of Xcode build 17F42's SDKs:
// `pixi run generate:apple` writes it again; never edit it.

impl NsApplication {
    /// `AppKit.NSApplication.updateWindowsItem(_:)`.
    #[cfg_attr(rydshift, rydshift_tool::apple(method = "updateWindowsItem(_:)"))]
    pub fn update_windows_item(&self, win: &NsWindow) {
        let _ = win;
        match self.absent {}
    }

    /// `AppKit.NSApplication.miniaturizeAll(_:)`.
    #[cfg_attr(rydshift, rydshift_tool::apple(method = "miniaturizeAll(_:)"))]
    pub fn miniaturize_all(&self, sender: Option<&NsObject>) {
        let _ = sender;
        match self.absent {}
    }

    /// `AppKit.NSApplication.isFullKeyboardAccessEnabled`.
    #[cfg_attr(
        rydshift,
        rydshift_tool::apple(property = "isFullKeyboardAccessEnabled")
    )]
    pub fn is_full_keyboard_access_enabled(&self) -> bool {
        match self.absent {}
    }

    /// `AppKit.NSApplication.servicesMenu`.
    #[cfg_attr(rydshift, rydshift_tool::apple(property = "servicesMenu"))]
    pub fn services_menu(&self) -> Option<NsMenu> {
        match self.absent {}
    }

    /// Sets `AppKit.NSApplication.servicesMenu`.
    #[cfg_attr(rydshift, rydshift_tool::apple(property = "servicesMenu", set))]
    pub fn set_services_menu(&self, value: Option<&NsMenu>) {
        let _ = value;
        match self.absent {}
    }

    /// `AppKit.NSApplication.registerServicesMenuSendTypes(_:returnTypes:)`.
    #[cfg_attr(
        rydshift,
        rydshift_tool::apple(method = "registerServicesMenuSendTypes(_:returnTypes:)")
    )]
    pub fn register_services_menu_send_types(
        &self,
        send_types: &[&NsPasteboardPasteboardType],
        return_types: &[&NsPasteboardPasteboardType],
    ) {
        let _ = (send_types, return_types);
        match self.absent {}
    }

    /// `AppKit.NSApplication.orderFrontStandardAboutPanel(_:)`.
    #[cfg_attr(
        rydshift,
        rydshift_tool::apple(method = "orderFrontStandardAboutPanel(_:)")
    )]
    pub fn order_front_standard_about_panel(&self, sender: Option<&NsObject>) {
        let _ = sender;
        match self.absent {}
    }

    /// `AppKit.NSApplication.userInterfaceLayoutDirection`.
    #[cfg_attr(
        rydshift,
        rydshift_tool::apple(property = "userInterfaceLayoutDirection")
    )]
    pub fn user_interface_layout_direction(&self) -> NsUserInterfaceLayoutDirection {
        match self.absent {}
    }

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
}

impl NsApplication {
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
        types: &NsApplicationRemoteNotificationType,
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
}

impl NsApplication {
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
}
