// AppKit, the Mac's interface.
//
// Written by `tooling/apple/` from the symbol graphs of Xcode build 17F42's SDKs:
// `pixi run generate:apple` writes it again; never edit it.

impl NsWorkspace {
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

    /// `AppKit.NSWorkspace.init()`.
    #[cfg_attr(rydshift, rydshift_tool::apple(init = "init()"))]
    pub fn new(platform: Platform) -> NsWorkspace {
        platform.never()
    }
}

/// `AppKit.NSWorkspace.Authorization`.
#[cfg_attr(
    rydshift,
    rydshift_tool::apple(class = "AppKit.NSWorkspace.Authorization")
)]
pub struct NsWorkspaceAuthorization {
    pub(crate) absent: Absent,
}

impl Clone for NsWorkspaceAuthorization {
    #[cfg_attr(rydshift, rydshift_tool::apple(identity))]
    fn clone(&self) -> Self {
        match self.absent {}
    }
}

impl NsWorkspaceAuthorization {
    /// The value as a `ObjectiveC.NSObject`, a class it descends from.
    #[cfg_attr(rydshift, rydshift_tool::apple(upcast))]
    pub fn as_ns_object(&self) -> NsObject {
        match self.absent {}
    }

    /// The value, where `object` is a `AppKit.NSWorkspace.Authorization`.
    #[cfg_attr(rydshift, rydshift_tool::apple(downcast))]
    pub fn downcast(object: &NsObject) -> Option<NsWorkspaceAuthorization> {
        let _ = object;
        None
    }

    /// Whether `other` is the same object.
    #[cfg_attr(rydshift, rydshift_tool::apple(identical))]
    pub fn identical(&self, other: &NsWorkspaceAuthorization) -> bool {
        let _ = other;
        match self.absent {}
    }
}

impl NsWorkspaceAuthorization {
    /// `AppKit.NSWorkspace.Authorization.init()`.
    #[cfg_attr(rydshift, rydshift_tool::apple(init = "init()"))]
    pub fn new(platform: Platform) -> NsWorkspaceAuthorization {
        platform.never()
    }
}

/// `AppKit.NSWorkspace.AuthorizationType`.
#[cfg_attr(
    rydshift,
    rydshift_tool::apple(raw = "AppKit.NSWorkspace.AuthorizationType")
)]
#[derive(Clone, Copy, PartialEq, Eq, Hash, Debug)]
pub struct NsWorkspaceAuthorizationType(pub isize);

impl NsWorkspaceAuthorizationType {
    /// `AppKit.NSWorkspace.AuthorizationType.createSymbolicLink`.
    pub const CREATE_SYMBOLIC_LINK: NsWorkspaceAuthorizationType = NsWorkspaceAuthorizationType(0);

    /// `AppKit.NSWorkspace.AuthorizationType.setAttributes`.
    pub const SET_ATTRIBUTES: NsWorkspaceAuthorizationType = NsWorkspaceAuthorizationType(1);

    /// `AppKit.NSWorkspace.AuthorizationType.replaceFile`.
    pub const REPLACE_FILE: NsWorkspaceAuthorizationType = NsWorkspaceAuthorizationType(2);
}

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
