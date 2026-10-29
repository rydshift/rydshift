// AppKit, the Mac's interface.
//
// Written by `tooling/apple/` from the symbol graphs of Xcode build 17F42's SDKs:
// `pixi run generate:apple` writes it again; never edit it.

impl NsWorkspace {
    /// `AppKit.NSWorkspace.urlForApplication(toOpen:)`.
    #[cfg_attr(rydshift, rydshift_tool::apple(method = "urlForApplication(toOpen:)"))]
    pub fn url_for_application_to_open(&self, url: &Url) -> Option<Url> {
        let _ = url;
        match self.absent {}
    }

    /// `AppKit.NSWorkspace.urlsForApplications(toOpen:)`.
    #[cfg_attr(
        rydshift,
        rydshift_tool::apple(method = "urlsForApplications(toOpen:)")
    )]
    pub fn urls_for_applications_to_open(&self, url: &Url) -> Vec<Url> {
        let _ = url;
        match self.absent {}
    }

    /// `AppKit.NSWorkspace.frontmostApplication`.
    #[cfg_attr(rydshift, rydshift_tool::apple(property = "frontmostApplication"))]
    pub fn frontmost_application(&self) -> Option<NsRunningApplication> {
        match self.absent {}
    }

    /// `AppKit.NSWorkspace.menuBarOwningApplication`.
    #[cfg_attr(rydshift, rydshift_tool::apple(property = "menuBarOwningApplication"))]
    pub fn menu_bar_owning_application(&self) -> Option<NsRunningApplication> {
        match self.absent {}
    }

    /// `AppKit.NSWorkspace.desktopImageURL(for:)`.
    #[cfg_attr(rydshift, rydshift_tool::apple(method = "desktopImageURL(for:)"))]
    pub fn desktop_image_url(&self, screen: &NsScreen) -> Option<Url> {
        let _ = screen;
        match self.absent {}
    }

    /// `AppKit.NSWorkspace.applicationUserInfoKey`.
    #[cfg_attr(
        rydshift,
        rydshift_tool::apple(static_property = "applicationUserInfoKey")
    )]
    pub fn application_user_info_key(platform: Platform) -> String {
        platform.never()
    }

    /// `AppKit.NSWorkspace.willLaunchApplicationNotification`.
    #[cfg_attr(
        rydshift,
        rydshift_tool::apple(static_property = "willLaunchApplicationNotification")
    )]
    pub fn will_launch_application_notification(platform: Platform) -> NsNotificationName {
        platform.never()
    }

    /// `AppKit.NSWorkspace.didLaunchApplicationNotification`.
    #[cfg_attr(
        rydshift,
        rydshift_tool::apple(static_property = "didLaunchApplicationNotification")
    )]
    pub fn did_launch_application_notification(platform: Platform) -> NsNotificationName {
        platform.never()
    }

    /// `AppKit.NSWorkspace.didTerminateApplicationNotification`.
    #[cfg_attr(
        rydshift,
        rydshift_tool::apple(static_property = "didTerminateApplicationNotification")
    )]
    pub fn did_terminate_application_notification(platform: Platform) -> NsNotificationName {
        platform.never()
    }

    /// `AppKit.NSWorkspace.didHideApplicationNotification`.
    #[cfg_attr(
        rydshift,
        rydshift_tool::apple(static_property = "didHideApplicationNotification")
    )]
    pub fn did_hide_application_notification(platform: Platform) -> NsNotificationName {
        platform.never()
    }
}

impl NsWorkspace {
    /// `AppKit.NSWorkspace.didUnhideApplicationNotification`.
    #[cfg_attr(
        rydshift,
        rydshift_tool::apple(static_property = "didUnhideApplicationNotification")
    )]
    pub fn did_unhide_application_notification(platform: Platform) -> NsNotificationName {
        platform.never()
    }

    /// `AppKit.NSWorkspace.didActivateApplicationNotification`.
    #[cfg_attr(
        rydshift,
        rydshift_tool::apple(static_property = "didActivateApplicationNotification")
    )]
    pub fn did_activate_application_notification(platform: Platform) -> NsNotificationName {
        platform.never()
    }

    /// `AppKit.NSWorkspace.didDeactivateApplicationNotification`.
    #[cfg_attr(
        rydshift,
        rydshift_tool::apple(static_property = "didDeactivateApplicationNotification")
    )]
    pub fn did_deactivate_application_notification(platform: Platform) -> NsNotificationName {
        platform.never()
    }

    /// `AppKit.NSWorkspace.localizedVolumeNameUserInfoKey`.
    #[cfg_attr(
        rydshift,
        rydshift_tool::apple(static_property = "localizedVolumeNameUserInfoKey")
    )]
    pub fn localized_volume_name_user_info_key(platform: Platform) -> String {
        platform.never()
    }

    /// `AppKit.NSWorkspace.volumeURLUserInfoKey`.
    #[cfg_attr(
        rydshift,
        rydshift_tool::apple(static_property = "volumeURLUserInfoKey")
    )]
    pub fn volume_url_user_info_key(platform: Platform) -> String {
        platform.never()
    }

    /// `AppKit.NSWorkspace.oldLocalizedVolumeNameUserInfoKey`.
    #[cfg_attr(
        rydshift,
        rydshift_tool::apple(static_property = "oldLocalizedVolumeNameUserInfoKey")
    )]
    pub fn old_localized_volume_name_user_info_key(platform: Platform) -> String {
        platform.never()
    }

    /// `AppKit.NSWorkspace.oldVolumeURLUserInfoKey`.
    #[cfg_attr(
        rydshift,
        rydshift_tool::apple(static_property = "oldVolumeURLUserInfoKey")
    )]
    pub fn old_volume_url_user_info_key(platform: Platform) -> String {
        platform.never()
    }

    /// `AppKit.NSWorkspace.didMountNotification`.
    #[cfg_attr(
        rydshift,
        rydshift_tool::apple(static_property = "didMountNotification")
    )]
    pub fn did_mount_notification(platform: Platform) -> NsNotificationName {
        platform.never()
    }

    /// `AppKit.NSWorkspace.didUnmountNotification`.
    #[cfg_attr(
        rydshift,
        rydshift_tool::apple(static_property = "didUnmountNotification")
    )]
    pub fn did_unmount_notification(platform: Platform) -> NsNotificationName {
        platform.never()
    }

    /// `AppKit.NSWorkspace.willUnmountNotification`.
    #[cfg_attr(
        rydshift,
        rydshift_tool::apple(static_property = "willUnmountNotification")
    )]
    pub fn will_unmount_notification(platform: Platform) -> NsNotificationName {
        platform.never()
    }
}

impl NsWorkspace {
    /// `AppKit.NSWorkspace.didRenameVolumeNotification`.
    #[cfg_attr(
        rydshift,
        rydshift_tool::apple(static_property = "didRenameVolumeNotification")
    )]
    pub fn did_rename_volume_notification(platform: Platform) -> NsNotificationName {
        platform.never()
    }

    /// `AppKit.NSWorkspace.willPowerOffNotification`.
    #[cfg_attr(
        rydshift,
        rydshift_tool::apple(static_property = "willPowerOffNotification")
    )]
    pub fn will_power_off_notification(platform: Platform) -> NsNotificationName {
        platform.never()
    }

    /// `AppKit.NSWorkspace.willSleepNotification`.
    #[cfg_attr(
        rydshift,
        rydshift_tool::apple(static_property = "willSleepNotification")
    )]
    pub fn will_sleep_notification(platform: Platform) -> NsNotificationName {
        platform.never()
    }

    /// `AppKit.NSWorkspace.didWakeNotification`.
    #[cfg_attr(
        rydshift,
        rydshift_tool::apple(static_property = "didWakeNotification")
    )]
    pub fn did_wake_notification(platform: Platform) -> NsNotificationName {
        platform.never()
    }

    /// `AppKit.NSWorkspace.screensDidSleepNotification`.
    #[cfg_attr(
        rydshift,
        rydshift_tool::apple(static_property = "screensDidSleepNotification")
    )]
    pub fn screens_did_sleep_notification(platform: Platform) -> NsNotificationName {
        platform.never()
    }

    /// `AppKit.NSWorkspace.screensDidWakeNotification`.
    #[cfg_attr(
        rydshift,
        rydshift_tool::apple(static_property = "screensDidWakeNotification")
    )]
    pub fn screens_did_wake_notification(platform: Platform) -> NsNotificationName {
        platform.never()
    }

    /// `AppKit.NSWorkspace.sessionDidBecomeActiveNotification`.
    #[cfg_attr(
        rydshift,
        rydshift_tool::apple(static_property = "sessionDidBecomeActiveNotification")
    )]
    pub fn session_did_become_active_notification(platform: Platform) -> NsNotificationName {
        platform.never()
    }

    /// `AppKit.NSWorkspace.sessionDidResignActiveNotification`.
    #[cfg_attr(
        rydshift,
        rydshift_tool::apple(static_property = "sessionDidResignActiveNotification")
    )]
    pub fn session_did_resign_active_notification(platform: Platform) -> NsNotificationName {
        platform.never()
    }

    /// `AppKit.NSWorkspace.didChangeFileLabelsNotification`.
    #[cfg_attr(
        rydshift,
        rydshift_tool::apple(static_property = "didChangeFileLabelsNotification")
    )]
    pub fn did_change_file_labels_notification(platform: Platform) -> NsNotificationName {
        platform.never()
    }

    /// `AppKit.NSWorkspace.activeSpaceDidChangeNotification`.
    #[cfg_attr(
        rydshift,
        rydshift_tool::apple(static_property = "activeSpaceDidChangeNotification")
    )]
    pub fn active_space_did_change_notification(platform: Platform) -> NsNotificationName {
        platform.never()
    }
}
