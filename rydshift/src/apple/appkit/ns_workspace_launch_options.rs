// AppKit, the Mac's interface.
//
// Written by `tooling/apple/` from the symbol graphs of Xcode build 17F42's SDKs:
// `pixi run generate:apple` writes it again; never edit it.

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

impl NsWorkspaceOpenConfiguration {
    /// `AppKit.NSWorkspace.OpenConfiguration.isForPrinting`.
    #[cfg_attr(rydshift, rydshift_tool::apple(property = "isForPrinting"))]
    pub fn is_for_printing(&self) -> bool {
        match self.absent {}
    }

    /// Sets `AppKit.NSWorkspace.OpenConfiguration.isForPrinting`.
    #[cfg_attr(rydshift, rydshift_tool::apple(property = "isForPrinting", set))]
    pub fn set_is_for_printing(&self, value: bool) {
        let _ = value;
        match self.absent {}
    }

    /// `AppKit.NSWorkspace.OpenConfiguration.createsNewApplicationInstance`.
    #[cfg_attr(
        rydshift,
        rydshift_tool::apple(property = "createsNewApplicationInstance")
    )]
    pub fn creates_new_application_instance(&self) -> bool {
        match self.absent {}
    }

    /// Sets `AppKit.NSWorkspace.OpenConfiguration.createsNewApplicationInstance`.
    #[cfg_attr(
        rydshift,
        rydshift_tool::apple(property = "createsNewApplicationInstance", set)
    )]
    pub fn set_creates_new_application_instance(&self, value: bool) {
        let _ = value;
        match self.absent {}
    }

    /// `AppKit.NSWorkspace.OpenConfiguration.allowsRunningApplicationSubstitution`.
    #[cfg_attr(
        rydshift,
        rydshift_tool::apple(property = "allowsRunningApplicationSubstitution")
    )]
    pub fn allows_running_application_substitution(&self) -> bool {
        match self.absent {}
    }

    /// Sets `AppKit.NSWorkspace.OpenConfiguration.allowsRunningApplicationSubstitution`.
    #[cfg_attr(
        rydshift,
        rydshift_tool::apple(property = "allowsRunningApplicationSubstitution", set)
    )]
    pub fn set_allows_running_application_substitution(&self, value: bool) {
        let _ = value;
        match self.absent {}
    }

    /// `AppKit.NSWorkspace.OpenConfiguration.arguments`.
    #[cfg_attr(rydshift, rydshift_tool::apple(property = "arguments"))]
    pub fn arguments(&self) -> Vec<String> {
        match self.absent {}
    }

    /// Sets `AppKit.NSWorkspace.OpenConfiguration.arguments`.
    #[cfg_attr(rydshift, rydshift_tool::apple(property = "arguments", set))]
    pub fn set_arguments(&self, value: &[&str]) {
        let _ = value;
        match self.absent {}
    }

    /// `AppKit.NSWorkspace.OpenConfiguration.appleEvent`.
    #[cfg_attr(rydshift, rydshift_tool::apple(property = "appleEvent"))]
    pub fn apple_event(&self) -> Option<NsAppleEventDescriptor> {
        match self.absent {}
    }

    /// Sets `AppKit.NSWorkspace.OpenConfiguration.appleEvent`.
    #[cfg_attr(rydshift, rydshift_tool::apple(property = "appleEvent", set))]
    pub fn set_apple_event(&self, value: Option<&NsAppleEventDescriptor>) {
        let _ = value;
        match self.absent {}
    }
}

impl NsWorkspaceOpenConfiguration {
    /// `AppKit.NSWorkspace.OpenConfiguration.requiresUniversalLinks`.
    #[cfg_attr(rydshift, rydshift_tool::apple(property = "requiresUniversalLinks"))]
    pub fn requires_universal_links(&self) -> bool {
        match self.absent {}
    }

    /// Sets `AppKit.NSWorkspace.OpenConfiguration.requiresUniversalLinks`.
    #[cfg_attr(
        rydshift,
        rydshift_tool::apple(property = "requiresUniversalLinks", set)
    )]
    pub fn set_requires_universal_links(&self, value: bool) {
        let _ = value;
        match self.absent {}
    }

    /// `AppKit.NSWorkspace.OpenConfiguration.init()`.
    #[cfg_attr(rydshift, rydshift_tool::apple(init = "init()"))]
    pub fn new(platform: Platform) -> NsWorkspaceOpenConfiguration {
        platform.never()
    }
}

/// `AppKit.NSWritingDirection`.
#[cfg_attr(rydshift, rydshift_tool::apple(raw = "AppKit.NSWritingDirection"))]
#[derive(Clone, Copy, PartialEq, Eq, Hash, Debug)]
pub struct NsWritingDirection(pub isize);
