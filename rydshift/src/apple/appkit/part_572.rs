// AppKit, the Mac's interface.
//
// Written by `tooling/apple/` from the symbol graphs of Xcode build 17F42's SDKs:
// `pixi run generate:apple` writes it again; never edit it.

impl NsWorkspace {
    /// `AppKit.NSWorkspace.runningApplications`.
    #[cfg_attr(rydshift, rydshift_tool::apple(property = "runningApplications"))]
    pub fn running_applications(&self) -> Vec<NsRunningApplication> {
        match self.absent {}
    }

    /// `AppKit.NSWorkspace.shared`.
    #[cfg_attr(rydshift, rydshift_tool::apple(static_property = "shared"))]
    pub fn shared(platform: Platform) -> NsWorkspace {
        platform.never()
    }

    /// `AppKit.NSWorkspace.notificationCenter`.
    #[cfg_attr(rydshift, rydshift_tool::apple(property = "notificationCenter"))]
    pub fn notification_center(&self) -> NotificationCenter {
        match self.absent {}
    }

    /// `AppKit.NSWorkspace.open(_:)`.
    #[cfg_attr(rydshift, rydshift_tool::apple(method = "open(_:)"))]
    pub fn open(&self, url: &Url) -> bool {
        let _ = url;
        match self.absent {}
    }

    /// `AppKit.NSWorkspace.selectFile(_:inFileViewerRootedAtPath:)`.
    #[cfg_attr(
        rydshift,
        rydshift_tool::apple(method = "selectFile(_:inFileViewerRootedAtPath:)")
    )]
    pub fn select_file(&self, full_path: Option<&str>, root_full_path: &str) -> bool {
        let _ = (full_path, root_full_path);
        match self.absent {}
    }

    /// `AppKit.NSWorkspace.activateFileViewerSelecting(_:)`.
    #[cfg_attr(
        rydshift,
        rydshift_tool::apple(method = "activateFileViewerSelecting(_:)")
    )]
    pub fn activate_file_viewer_selecting(&self, file_ur_ls: &[&Url]) {
        let _ = file_ur_ls;
        match self.absent {}
    }

    /// `AppKit.NSWorkspace.showSearchResults(forQueryString:)`.
    #[cfg_attr(
        rydshift,
        rydshift_tool::apple(method = "showSearchResults(forQueryString:)")
    )]
    pub fn show_search_results(&self, query_string: &str) -> bool {
        let _ = query_string;
        match self.absent {}
    }

    /// `AppKit.NSWorkspace.noteFileSystemChanged(_:)`.
    #[cfg_attr(rydshift, rydshift_tool::apple(method = "noteFileSystemChanged(_:)"))]
    pub fn note_file_system_changed(&self, path: &str) {
        let _ = path;
        match self.absent {}
    }

    /// `AppKit.NSWorkspace.isFilePackage(atPath:)`.
    #[cfg_attr(rydshift, rydshift_tool::apple(method = "isFilePackage(atPath:)"))]
    pub fn is_file_package(&self, full_path: &str) -> bool {
        let _ = full_path;
        match self.absent {}
    }

    /// `AppKit.NSWorkspace.icon(forFile:)`.
    #[cfg_attr(rydshift, rydshift_tool::apple(method = "icon(forFile:)"))]
    pub fn icon_for_file(&self, full_path: &str) -> NsImage {
        let _ = full_path;
        match self.absent {}
    }
}

impl NsWorkspace {
    /// `AppKit.NSWorkspace.icon(forFiles:)`.
    #[cfg_attr(rydshift, rydshift_tool::apple(method = "icon(forFiles:)"))]
    pub fn icon_for_files(&self, full_paths: &[&str]) -> Option<NsImage> {
        let _ = full_paths;
        match self.absent {}
    }

    /// `AppKit.NSWorkspace.setIcon(_:forFile:options:)`.
    #[cfg_attr(rydshift, rydshift_tool::apple(method = "setIcon(_:forFile:options:)"))]
    pub fn set_icon(
        &self,
        image: Option<&NsImage>,
        full_path: &str,
        options: NsWorkspaceIconCreationOptions,
    ) -> bool {
        let _ = (image, full_path, options);
        match self.absent {}
    }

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
}
