// AppKit, the Mac's interface.
//
// Written by `tooling/apple/` from the symbol graphs of Xcode build 17F42's SDKs:
// `pixi run generate:apple` writes it again; never edit it.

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
    rydshift_tool::apple(structure = "AppKit.NSWorkspace.IconCreationOptions")
)]
pub struct NsWorkspaceIconCreationOptions {
    pub(crate) absent: Absent,
}

impl Clone for NsWorkspaceIconCreationOptions {
    #[cfg_attr(rydshift, rydshift_tool::apple(identity))]
    fn clone(&self) -> Self {
        match self.absent {}
    }
}

impl NsWorkspaceIconCreationOptions {
    /// `AppKit.NSWorkspace.IconCreationOptions.excludeQuickDrawElementsIconCreationOption`.
    #[cfg_attr(
        rydshift,
        rydshift_tool::apple(static_property = "excludeQuickDrawElementsIconCreationOption")
    )]
    pub fn exclude_quick_draw_elements_icon_creation_option(
        platform: Platform,
    ) -> NsWorkspaceIconCreationOptions {
        platform.never()
    }

    /// `AppKit.NSWorkspace.IconCreationOptions.exclude10_4ElementsIconCreationOption`.
    #[cfg_attr(
        rydshift,
        rydshift_tool::apple(static_property = "exclude10_4ElementsIconCreationOption")
    )]
    pub fn exclude10_4_elements_icon_creation_option(
        platform: Platform,
    ) -> NsWorkspaceIconCreationOptions {
        platform.never()
    }
}

/// `AppKit.NSWorkspace.LaunchOptions`.
#[cfg_attr(
    rydshift,
    rydshift_tool::apple(structure = "AppKit.NSWorkspace.LaunchOptions")
)]
pub struct NsWorkspaceLaunchOptions {
    pub(crate) absent: Absent,
}

impl Clone for NsWorkspaceLaunchOptions {
    #[cfg_attr(rydshift, rydshift_tool::apple(identity))]
    fn clone(&self) -> Self {
        match self.absent {}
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
