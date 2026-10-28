// AppKit, the Mac's interface.
//
// Written by `tooling/apple/` from the symbol graphs of Xcode build 17F42's SDKs:
// `pixi run generate:apple` writes it again; never edit it.

/// `AppKit.NSWorkspace`.
#[cfg_attr(rydshift, rydshift_tool::apple(class = "AppKit.NSWorkspace"))]
pub struct NsWorkspace {
    pub(crate) absent: Absent,
}

impl Clone for NsWorkspace {
    #[cfg_attr(rydshift, rydshift_tool::apple(identity))]
    fn clone(&self) -> Self {
        match self.absent {}
    }
}

impl NsWorkspace {
    /// The value as a `ObjectiveC.NSObject`, a class it descends from.
    #[cfg_attr(rydshift, rydshift_tool::apple(upcast))]
    pub fn as_ns_object(&self) -> NsObject {
        match self.absent {}
    }

    /// The value, where `object` is a `AppKit.NSWorkspace`.
    #[cfg_attr(rydshift, rydshift_tool::apple(downcast))]
    pub fn downcast(object: &NsObject) -> Option<NsWorkspace> {
        let _ = object;
        None
    }

    /// Whether `other` is the same object.
    #[cfg_attr(rydshift, rydshift_tool::apple(identical))]
    pub fn identical(&self, other: &NsWorkspace) -> bool {
        let _ = other;
        match self.absent {}
    }
}

impl NsWorkspace {
    /// `AppKit.NSWorkspace.runningApplications`.
    #[cfg_attr(rydshift, rydshift_tool::apple(property = "runningApplications"))]
    pub fn running_applications(&self) -> Vec<NsRunningApplication> {
        match self.absent {}
    }

    /// `AppKit.NSWorkspace.accessibilityDisplayShouldIncreaseContrast`.
    #[cfg_attr(
        rydshift,
        rydshift_tool::apple(property = "accessibilityDisplayShouldIncreaseContrast")
    )]
    pub fn accessibility_display_should_increase_contrast(&self) -> bool {
        match self.absent {}
    }

    /// `AppKit.NSWorkspace.accessibilityDisplayShouldDifferentiateWithoutColor`.
    #[cfg_attr(
        rydshift,
        rydshift_tool::apple(property = "accessibilityDisplayShouldDifferentiateWithoutColor")
    )]
    pub fn accessibility_display_should_differentiate_without_color(&self) -> bool {
        match self.absent {}
    }

    /// `AppKit.NSWorkspace.accessibilityDisplayShouldReduceTransparency`.
    #[cfg_attr(
        rydshift,
        rydshift_tool::apple(property = "accessibilityDisplayShouldReduceTransparency")
    )]
    pub fn accessibility_display_should_reduce_transparency(&self) -> bool {
        match self.absent {}
    }

    /// `AppKit.NSWorkspace.accessibilityDisplayShouldReduceMotion`.
    #[cfg_attr(
        rydshift,
        rydshift_tool::apple(property = "accessibilityDisplayShouldReduceMotion")
    )]
    pub fn accessibility_display_should_reduce_motion(&self) -> bool {
        match self.absent {}
    }

    /// `AppKit.NSWorkspace.accessibilityDisplayShouldInvertColors`.
    #[cfg_attr(
        rydshift,
        rydshift_tool::apple(property = "accessibilityDisplayShouldInvertColors")
    )]
    pub fn accessibility_display_should_invert_colors(&self) -> bool {
        match self.absent {}
    }

    /// `AppKit.NSWorkspace.isVoiceOverEnabled`.
    #[cfg_attr(rydshift, rydshift_tool::apple(property = "isVoiceOverEnabled"))]
    pub fn is_voice_over_enabled(&self) -> bool {
        match self.absent {}
    }

    /// `AppKit.NSWorkspace.isSwitchControlEnabled`.
    #[cfg_attr(rydshift, rydshift_tool::apple(property = "isSwitchControlEnabled"))]
    pub fn is_switch_control_enabled(&self) -> bool {
        match self.absent {}
    }

    /// `AppKit.NSWorkspace.accessibilityDisplayOptionsDidChangeNotification`.
    #[cfg_attr(
        rydshift,
        rydshift_tool::apple(static_property = "accessibilityDisplayOptionsDidChangeNotification")
    )]
    pub fn accessibility_display_options_did_change_notification(
        platform: Platform,
    ) -> NsNotificationName {
        platform.never()
    }

    /// `AppKit.NSWorkspace.shared`.
    #[cfg_attr(rydshift, rydshift_tool::apple(static_property = "shared"))]
    pub fn shared(platform: Platform) -> NsWorkspace {
        platform.never()
    }
}

impl NsWorkspace {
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
        options: &NsWorkspaceIconCreationOptions,
    ) -> bool {
        let _ = (image, full_path, options);
        match self.absent {}
    }
}
