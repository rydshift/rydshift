// AppKit, the Mac's interface.
//
// Written by `tooling/apple/` from the symbol graphs of Xcode build 17F42's SDKs:
// `pixi run generate:apple` writes it again; never edit it.

/// `AppKit.NSWorkspace.DesktopImageOptionKey`.
#[cfg_attr(
    rydshift,
    rydshift_tool::apple(structure = "AppKit.NSWorkspace.DesktopImageOptionKey")
)]
pub struct NsWorkspaceDesktopImageOptionKey {
    pub(crate) absent: Absent,
}

impl Clone for NsWorkspaceDesktopImageOptionKey {
    #[cfg_attr(rydshift, rydshift_tool::apple(identity))]
    fn clone(&self) -> Self {
        match self.absent {}
    }
}

impl NsWorkspaceDesktopImageOptionKey {
    /// `AppKit.NSWorkspace.DesktopImageOptionKey.init(rawValue:)`.
    #[cfg_attr(rydshift, rydshift_tool::apple(init = "init(rawValue:)"))]
    pub fn with_raw_value(platform: Platform, raw_value: &str) -> NsWorkspaceDesktopImageOptionKey {
        let _ = raw_value;
        platform.never()
    }

    /// `AppKit.NSWorkspace.DesktopImageOptionKey.imageScaling`.
    #[cfg_attr(rydshift, rydshift_tool::apple(static_property = "imageScaling"))]
    pub fn image_scaling(platform: Platform) -> NsWorkspaceDesktopImageOptionKey {
        platform.never()
    }

    /// `AppKit.NSWorkspace.DesktopImageOptionKey.allowClipping`.
    #[cfg_attr(rydshift, rydshift_tool::apple(static_property = "allowClipping"))]
    pub fn allow_clipping(platform: Platform) -> NsWorkspaceDesktopImageOptionKey {
        platform.never()
    }

    /// `AppKit.NSWorkspace.DesktopImageOptionKey.fillColor`.
    #[cfg_attr(rydshift, rydshift_tool::apple(static_property = "fillColor"))]
    pub fn fill_color(platform: Platform) -> NsWorkspaceDesktopImageOptionKey {
        platform.never()
    }
}

/// `AppKit.NSWorkspace.IconCreationOptions`.
#[cfg_attr(
    rydshift,
    rydshift_tool::apple(raw = "AppKit.NSWorkspace.IconCreationOptions", options)
)]
#[derive(Clone, Copy, PartialEq, Eq, Hash, Debug)]
pub struct NsWorkspaceIconCreationOptions(pub usize);

impl std::ops::BitOr for NsWorkspaceIconCreationOptions {
    type Output = NsWorkspaceIconCreationOptions;

    fn bitor(self, other: NsWorkspaceIconCreationOptions) -> NsWorkspaceIconCreationOptions {
        NsWorkspaceIconCreationOptions(self.0 | other.0)
    }
}

impl NsWorkspaceIconCreationOptions {
    /// `AppKit.NSWorkspace.IconCreationOptions.excludeQuickDrawElementsIconCreationOption`.
    pub const EXCLUDE_QUICK_DRAW_ELEMENTS_ICON_CREATION_OPTION: NsWorkspaceIconCreationOptions =
        NsWorkspaceIconCreationOptions(2);

    /// `AppKit.NSWorkspace.IconCreationOptions.exclude10_4ElementsIconCreationOption`.
    pub const EXCLUDE_10_4_ELEMENTS_ICON_CREATION_OPTION: NsWorkspaceIconCreationOptions =
        NsWorkspaceIconCreationOptions(4);
}

/// `AppKit.NSWorkspace.LaunchOptions`.
#[cfg_attr(
    rydshift,
    rydshift_tool::apple(raw = "AppKit.NSWorkspace.LaunchOptions", options)
)]
#[derive(Clone, Copy, PartialEq, Eq, Hash, Debug)]
pub struct NsWorkspaceLaunchOptions(pub usize);

impl std::ops::BitOr for NsWorkspaceLaunchOptions {
    type Output = NsWorkspaceLaunchOptions;

    fn bitor(self, other: NsWorkspaceLaunchOptions) -> NsWorkspaceLaunchOptions {
        NsWorkspaceLaunchOptions(self.0 | other.0)
    }
}

/// `AppKit.NSWorkspace.OpenConfiguration`.
#[cfg_attr(
    rydshift,
    rydshift_tool::apple(class = "AppKit.NSWorkspace.OpenConfiguration")
)]
pub struct NsWorkspaceOpenConfiguration {
    pub(crate) absent: Absent,
}

impl Clone for NsWorkspaceOpenConfiguration {
    #[cfg_attr(rydshift, rydshift_tool::apple(identity))]
    fn clone(&self) -> Self {
        match self.absent {}
    }
}

impl NsWorkspaceOpenConfiguration {
    /// The value as a `ObjectiveC.NSObject`, a class it descends from.
    #[cfg_attr(rydshift, rydshift_tool::apple(upcast))]
    pub fn as_ns_object(&self) -> NsObject {
        match self.absent {}
    }

    /// The value, where `object` is a `AppKit.NSWorkspace.OpenConfiguration`.
    #[cfg_attr(rydshift, rydshift_tool::apple(downcast))]
    pub fn downcast(object: &NsObject) -> Option<NsWorkspaceOpenConfiguration> {
        let _ = object;
        None
    }

    /// Whether `other` is the same object.
    #[cfg_attr(rydshift, rydshift_tool::apple(identical))]
    pub fn identical(&self, other: &NsWorkspaceOpenConfiguration) -> bool {
        let _ = other;
        match self.absent {}
    }
}

impl NsWorkspaceOpenConfiguration {
    /// `AppKit.NSWorkspace.OpenConfiguration.promptsUserIfNeeded`.
    #[cfg_attr(rydshift, rydshift_tool::apple(property = "promptsUserIfNeeded"))]
    pub fn prompts_user_if_needed(&self) -> bool {
        match self.absent {}
    }

    /// Sets `AppKit.NSWorkspace.OpenConfiguration.promptsUserIfNeeded`.
    #[cfg_attr(rydshift, rydshift_tool::apple(property = "promptsUserIfNeeded", set))]
    pub fn set_prompts_user_if_needed(&self, value: bool) {
        let _ = value;
        match self.absent {}
    }

    /// `AppKit.NSWorkspace.OpenConfiguration.addsToRecentItems`.
    #[cfg_attr(rydshift, rydshift_tool::apple(property = "addsToRecentItems"))]
    pub fn adds_to_recent_items(&self) -> bool {
        match self.absent {}
    }

    /// Sets `AppKit.NSWorkspace.OpenConfiguration.addsToRecentItems`.
    #[cfg_attr(rydshift, rydshift_tool::apple(property = "addsToRecentItems", set))]
    pub fn set_adds_to_recent_items(&self, value: bool) {
        let _ = value;
        match self.absent {}
    }

    /// `AppKit.NSWorkspace.OpenConfiguration.activates`.
    #[cfg_attr(rydshift, rydshift_tool::apple(property = "activates"))]
    pub fn activates(&self) -> bool {
        match self.absent {}
    }

    /// Sets `AppKit.NSWorkspace.OpenConfiguration.activates`.
    #[cfg_attr(rydshift, rydshift_tool::apple(property = "activates", set))]
    pub fn set_activates(&self, value: bool) {
        let _ = value;
        match self.absent {}
    }

    /// `AppKit.NSWorkspace.OpenConfiguration.hides`.
    #[cfg_attr(rydshift, rydshift_tool::apple(property = "hides"))]
    pub fn hides(&self) -> bool {
        match self.absent {}
    }

    /// Sets `AppKit.NSWorkspace.OpenConfiguration.hides`.
    #[cfg_attr(rydshift, rydshift_tool::apple(property = "hides", set))]
    pub fn set_hides(&self, value: bool) {
        let _ = value;
        match self.absent {}
    }

    /// `AppKit.NSWorkspace.OpenConfiguration.hidesOthers`.
    #[cfg_attr(rydshift, rydshift_tool::apple(property = "hidesOthers"))]
    pub fn hides_others(&self) -> bool {
        match self.absent {}
    }

    /// Sets `AppKit.NSWorkspace.OpenConfiguration.hidesOthers`.
    #[cfg_attr(rydshift, rydshift_tool::apple(property = "hidesOthers", set))]
    pub fn set_hides_others(&self, value: bool) {
        let _ = value;
        match self.absent {}
    }
}
