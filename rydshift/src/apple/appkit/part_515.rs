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
#[cfg_attr(rydshift, rydshift_tool::apple(cases = "AppKit.NSWritingDirection"))]
#[derive(Clone, Copy, PartialEq, Eq, Hash, Debug)]
pub enum NsWritingDirection {
    #[cfg_attr(rydshift, rydshift_tool::apple(case = "natural"))]
    Natural,
    #[cfg_attr(rydshift, rydshift_tool::apple(case = "leftToRight"))]
    LeftToRight,
    #[cfg_attr(rydshift, rydshift_tool::apple(case = "rightToLeft"))]
    RightToLeft,
}

/// `AppKit.NSWritingDirectionFormatType`.
#[cfg_attr(
    rydshift,
    rydshift_tool::apple(cases = "AppKit.NSWritingDirectionFormatType")
)]
#[derive(Clone, Copy, PartialEq, Eq, Hash, Debug)]
pub enum NsWritingDirectionFormatType {
    #[cfg_attr(rydshift, rydshift_tool::apple(case = "embedding"))]
    Embedding,
    #[cfg_attr(rydshift, rydshift_tool::apple(case = "override"))]
    Override,
}

/// `AppKit.NSWritingToolsBehavior`.
#[cfg_attr(
    rydshift,
    rydshift_tool::apple(cases = "AppKit.NSWritingToolsBehavior")
)]
#[derive(Clone, Copy, PartialEq, Eq, Hash, Debug)]
pub enum NsWritingToolsBehavior {
    #[cfg_attr(rydshift, rydshift_tool::apple(case = "none"))]
    None,
    #[cfg_attr(rydshift, rydshift_tool::apple(case = "default"))]
    Default,
    #[cfg_attr(rydshift, rydshift_tool::apple(case = "complete"))]
    Complete,
    #[cfg_attr(rydshift, rydshift_tool::apple(case = "limited"))]
    Limited,
}

/// `AppKit.NSWritingToolsResultOptions`.
#[cfg_attr(
    rydshift,
    rydshift_tool::apple(structure = "AppKit.NSWritingToolsResultOptions")
)]
pub struct NsWritingToolsResultOptions {
    pub(crate) absent: Absent,
}

impl Clone for NsWritingToolsResultOptions {
    #[cfg_attr(rydshift, rydshift_tool::apple(identity))]
    fn clone(&self) -> Self {
        match self.absent {}
    }
}

impl NsWritingToolsResultOptions {
    /// `AppKit.NSWritingToolsResultOptions.plainText`.
    #[cfg_attr(rydshift, rydshift_tool::apple(static_property = "plainText"))]
    pub fn plain_text(platform: Platform) -> NsWritingToolsResultOptions {
        platform.never()
    }

    /// `AppKit.NSWritingToolsResultOptions.richText`.
    #[cfg_attr(rydshift, rydshift_tool::apple(static_property = "richText"))]
    pub fn rich_text(platform: Platform) -> NsWritingToolsResultOptions {
        platform.never()
    }

    /// `AppKit.NSWritingToolsResultOptions.list`.
    #[cfg_attr(rydshift, rydshift_tool::apple(static_property = "list"))]
    pub fn list(platform: Platform) -> NsWritingToolsResultOptions {
        platform.never()
    }

    /// `AppKit.NSWritingToolsResultOptions.table`.
    #[cfg_attr(rydshift, rydshift_tool::apple(static_property = "table"))]
    pub fn table(platform: Platform) -> NsWritingToolsResultOptions {
        platform.never()
    }

    /// `AppKit.NSWritingToolsResultOptions.presentationIntent`.
    #[cfg_attr(
        rydshift,
        rydshift_tool::apple(static_property = "presentationIntent", available = "macOS 26.0")
    )]
    pub fn presentation_intent(
        platform: Platform,
        since: SinceMacos26_0,
    ) -> NsWritingToolsResultOptions {
        let _ = since;
        platform.never()
    }
}
