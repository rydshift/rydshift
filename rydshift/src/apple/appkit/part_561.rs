// AppKit, the Mac's interface.
//
// Written by `tooling/apple/` from the symbol graphs of Xcode build 17F42's SDKs:
// `pixi run generate:apple` writes it again; never edit it.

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

impl NsWritingDirection {
    /// `AppKit.NSWritingDirection.natural`.
    pub const NATURAL: NsWritingDirection = NsWritingDirection(-1);

    /// `AppKit.NSWritingDirection.leftToRight`.
    pub const LEFT_TO_RIGHT: NsWritingDirection = NsWritingDirection(0);

    /// `AppKit.NSWritingDirection.rightToLeft`.
    pub const RIGHT_TO_LEFT: NsWritingDirection = NsWritingDirection(1);
}

/// `AppKit.NSWritingDirectionFormatType`.
#[cfg_attr(
    rydshift,
    rydshift_tool::apple(raw = "AppKit.NSWritingDirectionFormatType")
)]
#[derive(Clone, Copy, PartialEq, Eq, Hash, Debug)]
pub struct NsWritingDirectionFormatType(pub isize);

impl NsWritingDirectionFormatType {
    /// `AppKit.NSWritingDirectionFormatType.embedding`.
    pub const EMBEDDING: NsWritingDirectionFormatType = NsWritingDirectionFormatType(0);

    /// `AppKit.NSWritingDirectionFormatType.override`.
    pub const OVERRIDE: NsWritingDirectionFormatType = NsWritingDirectionFormatType(2);
}

/// `AppKit.NSWritingToolsBehavior`.
#[cfg_attr(rydshift, rydshift_tool::apple(raw = "AppKit.NSWritingToolsBehavior"))]
#[derive(Clone, Copy, PartialEq, Eq, Hash, Debug)]
pub struct NsWritingToolsBehavior(pub isize);

impl NsWritingToolsBehavior {
    /// `AppKit.NSWritingToolsBehavior.none`.
    pub const NONE: NsWritingToolsBehavior = NsWritingToolsBehavior(-1);

    /// `AppKit.NSWritingToolsBehavior.default`.
    pub const DEFAULT: NsWritingToolsBehavior = NsWritingToolsBehavior(0);

    /// `AppKit.NSWritingToolsBehavior.complete`.
    pub const COMPLETE: NsWritingToolsBehavior = NsWritingToolsBehavior(1);

    /// `AppKit.NSWritingToolsBehavior.limited`.
    pub const LIMITED: NsWritingToolsBehavior = NsWritingToolsBehavior(2);
}

/// `AppKit.NSWritingToolsResultOptions`.
#[cfg_attr(
    rydshift,
    rydshift_tool::apple(raw = "AppKit.NSWritingToolsResultOptions", options)
)]
#[derive(Clone, Copy, PartialEq, Eq, Hash, Debug)]
pub struct NsWritingToolsResultOptions(pub usize);

impl std::ops::BitOr for NsWritingToolsResultOptions {
    type Output = NsWritingToolsResultOptions;

    fn bitor(self, other: NsWritingToolsResultOptions) -> NsWritingToolsResultOptions {
        NsWritingToolsResultOptions(self.0 | other.0)
    }
}

impl NsWritingToolsResultOptions {
    /// `AppKit.NSWritingToolsResultOptions.plainText`.
    pub const PLAIN_TEXT: NsWritingToolsResultOptions = NsWritingToolsResultOptions(1);

    /// `AppKit.NSWritingToolsResultOptions.richText`.
    pub const RICH_TEXT: NsWritingToolsResultOptions = NsWritingToolsResultOptions(2);

    /// `AppKit.NSWritingToolsResultOptions.list`.
    pub const LIST: NsWritingToolsResultOptions = NsWritingToolsResultOptions(4);

    /// `AppKit.NSWritingToolsResultOptions.table`.
    pub const TABLE: NsWritingToolsResultOptions = NsWritingToolsResultOptions(8);

    /// `AppKit.NSWritingToolsResultOptions.presentationIntent`.
    pub const PRESENTATION_INTENT: NsWritingToolsResultOptions = NsWritingToolsResultOptions(16);
}
