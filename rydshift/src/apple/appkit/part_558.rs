// AppKit, the Mac's interface.
//
// Written by `tooling/apple/` from the symbol graphs of Xcode build 17F42's SDKs:
// `pixi run generate:apple` writes it again; never edit it.

impl NsWorkspace {
    /// `AppKit.NSWorkspace.fileLabels`.
    #[cfg_attr(rydshift, rydshift_tool::apple(property = "fileLabels"))]
    pub fn file_labels(&self) -> Vec<String> {
        match self.absent {}
    }

    /// `AppKit.NSWorkspace.fileLabelColors`.
    #[cfg_attr(rydshift, rydshift_tool::apple(property = "fileLabelColors"))]
    pub fn file_label_colors(&self) -> Vec<NsColor> {
        match self.absent {}
    }

    /// `AppKit.NSWorkspace.unmountAndEjectDevice(atPath:)`.
    #[cfg_attr(
        rydshift,
        rydshift_tool::apple(method = "unmountAndEjectDevice(atPath:)")
    )]
    pub fn unmount_and_eject_device_at_path(&self, path: &str) -> bool {
        let _ = path;
        match self.absent {}
    }

    /// `AppKit.NSWorkspace.unmountAndEjectDevice(at:)`.
    #[cfg_attr(
        rydshift,
        rydshift_tool::apple(method = "unmountAndEjectDevice(at:)", throws)
    )]
    pub fn unmount_and_eject_device_at(&self, url: &Url) -> Result<(), Error> {
        let _ = url;
        match self.absent {}
    }

    /// `AppKit.NSWorkspace.extendPowerOff(by:)`.
    #[cfg_attr(rydshift, rydshift_tool::apple(method = "extendPowerOff(by:)"))]
    pub fn extend_power_off(&self, requested: isize) -> isize {
        let _ = requested;
        match self.absent {}
    }

    /// `AppKit.NSWorkspace.hideOtherApplications()`.
    #[cfg_attr(rydshift, rydshift_tool::apple(method = "hideOtherApplications()"))]
    pub fn hide_other_applications(&self) {
        match self.absent {}
    }

    /// `AppKit.NSWorkspace.urlForApplication(withBundleIdentifier:)`.
    #[cfg_attr(
        rydshift,
        rydshift_tool::apple(method = "urlForApplication(withBundleIdentifier:)")
    )]
    pub fn url_for_application_with_bundle_identifier(
        &self,
        bundle_identifier: &str,
    ) -> Option<Url> {
        let _ = bundle_identifier;
        match self.absent {}
    }

    /// `AppKit.NSWorkspace.urlsForApplications(withBundleIdentifier:)`.
    #[cfg_attr(
        rydshift,
        rydshift_tool::apple(method = "urlsForApplications(withBundleIdentifier:)")
    )]
    pub fn urls_for_applications_with_bundle_identifier(
        &self,
        bundle_identifier: &str,
    ) -> Vec<Url> {
        let _ = bundle_identifier;
        match self.absent {}
    }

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
}

impl NsWorkspace {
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
}
