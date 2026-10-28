// AppKit, the Mac's interface.
//
// Written by `tooling/apple/` from the symbol graphs of Xcode build 17F42's SDKs:
// `pixi run generate:apple` writes it again; never edit it.

impl NsRunningApplication {
    /// `AppKit.NSRunningApplication.current`.
    #[cfg_attr(rydshift, rydshift_tool::apple(static_property = "current"))]
    pub fn current(platform: Platform) -> NsRunningApplication {
        platform.never()
    }

    /// `AppKit.NSRunningApplication.terminateAutomaticallyTerminableApplications()`.
    #[cfg_attr(
        rydshift,
        rydshift_tool::apple(static_method = "terminateAutomaticallyTerminableApplications()")
    )]
    pub fn terminate_automatically_terminable_applications(platform: Platform) {
        platform.never()
    }

    /// `AppKit.NSRunningApplication.init()`.
    #[cfg_attr(rydshift, rydshift_tool::apple(init = "init()"))]
    pub fn new(platform: Platform) -> NsRunningApplication {
        platform.never()
    }
}

/// `AppKit.NSSavePanel`.
#[cfg_attr(
    rydshift,
    rydshift_tool::apple(class = "AppKit.NSSavePanel", main_actor)
)]
pub struct NsSavePanel {
    pub(crate) absent: Absent,
    /// Keeps the value on the main thread, which made it.
    local: PhantomData<*const ()>,
}

impl Clone for NsSavePanel {
    #[cfg_attr(rydshift, rydshift_tool::apple(identity))]
    fn clone(&self) -> Self {
        let _ = self.local;
        match self.absent {}
    }
}

impl NsSavePanel {
    /// The value as a `AppKit.NSPanel`, a class it descends from.
    #[cfg_attr(rydshift, rydshift_tool::apple(upcast))]
    pub fn as_ns_panel(&self) -> NsPanel {
        match self.absent {}
    }

    /// The value as a `AppKit.NSWindow`, a class it descends from.
    #[cfg_attr(rydshift, rydshift_tool::apple(upcast))]
    pub fn as_ns_window(&self) -> NsWindow {
        match self.absent {}
    }

    /// The value as a `AppKit.NSResponder`, a class it descends from.
    #[cfg_attr(rydshift, rydshift_tool::apple(upcast))]
    pub fn as_ns_responder(&self) -> NsResponder {
        match self.absent {}
    }

    /// The value as a `ObjectiveC.NSObject`, a class it descends from.
    #[cfg_attr(rydshift, rydshift_tool::apple(upcast))]
    pub fn as_ns_object(&self) -> NsObject {
        match self.absent {}
    }

    /// The value, where `object` is a `AppKit.NSSavePanel`.
    #[cfg_attr(rydshift, rydshift_tool::apple(downcast))]
    pub fn downcast(object: &NsObject) -> Option<NsSavePanel> {
        let _ = object;
        None
    }

    /// Whether `other` is the same object.
    #[cfg_attr(rydshift, rydshift_tool::apple(identical))]
    pub fn identical(&self, other: &NsSavePanel) -> bool {
        let _ = other;
        match self.absent {}
    }
}

impl NsSavePanel {
    /// `AppKit.NSSavePanel.url`.
    #[cfg_attr(rydshift, rydshift_tool::apple(property = "url"))]
    pub fn url(&self) -> Option<Url> {
        match self.absent {}
    }

    /// `AppKit.NSSavePanel.identifier`.
    #[cfg_attr(rydshift, rydshift_tool::apple(property = "identifier"))]
    pub fn identifier(&self) -> Option<NsUserInterfaceItemIdentifier> {
        match self.absent {}
    }

    /// Sets `AppKit.NSSavePanel.identifier`.
    #[cfg_attr(rydshift, rydshift_tool::apple(property = "identifier", set))]
    pub fn set_identifier(&self, value: Option<&NsUserInterfaceItemIdentifier>) {
        let _ = value;
        match self.absent {}
    }

    /// `AppKit.NSSavePanel.directoryURL`.
    #[cfg_attr(rydshift, rydshift_tool::apple(property = "directoryURL"))]
    pub fn directory_url(&self) -> Option<Url> {
        match self.absent {}
    }

    /// Sets `AppKit.NSSavePanel.directoryURL`.
    #[cfg_attr(rydshift, rydshift_tool::apple(property = "directoryURL", set))]
    pub fn set_directory_url(&self, value: Option<&Url>) {
        let _ = value;
        match self.absent {}
    }

    /// `AppKit.NSSavePanel.allowsOtherFileTypes`.
    #[cfg_attr(rydshift, rydshift_tool::apple(property = "allowsOtherFileTypes"))]
    pub fn allows_other_file_types(&self) -> bool {
        match self.absent {}
    }

    /// Sets `AppKit.NSSavePanel.allowsOtherFileTypes`.
    #[cfg_attr(rydshift, rydshift_tool::apple(property = "allowsOtherFileTypes", set))]
    pub fn set_allows_other_file_types(&self, value: bool) {
        let _ = value;
        match self.absent {}
    }

    /// `AppKit.NSSavePanel.accessoryView`.
    #[cfg_attr(rydshift, rydshift_tool::apple(property = "accessoryView"))]
    pub fn accessory_view(&self) -> Option<NsView> {
        match self.absent {}
    }

    /// Sets `AppKit.NSSavePanel.accessoryView`.
    #[cfg_attr(rydshift, rydshift_tool::apple(property = "accessoryView", set))]
    pub fn set_accessory_view(&self, value: Option<&NsView>) {
        let _ = value;
        match self.absent {}
    }

    /// `AppKit.NSSavePanel.isExpanded`.
    #[cfg_attr(rydshift, rydshift_tool::apple(property = "isExpanded"))]
    pub fn is_expanded(&self) -> bool {
        match self.absent {}
    }
}

impl NsSavePanel {
    /// `AppKit.NSSavePanel.canCreateDirectories`.
    #[cfg_attr(rydshift, rydshift_tool::apple(property = "canCreateDirectories"))]
    pub fn can_create_directories(&self) -> bool {
        match self.absent {}
    }

    /// Sets `AppKit.NSSavePanel.canCreateDirectories`.
    #[cfg_attr(rydshift, rydshift_tool::apple(property = "canCreateDirectories", set))]
    pub fn set_can_create_directories(&self, value: bool) {
        let _ = value;
        match self.absent {}
    }

    /// `AppKit.NSSavePanel.canSelectHiddenExtension`.
    #[cfg_attr(rydshift, rydshift_tool::apple(property = "canSelectHiddenExtension"))]
    pub fn can_select_hidden_extension(&self) -> bool {
        match self.absent {}
    }

    /// Sets `AppKit.NSSavePanel.canSelectHiddenExtension`.
    #[cfg_attr(
        rydshift,
        rydshift_tool::apple(property = "canSelectHiddenExtension", set)
    )]
    pub fn set_can_select_hidden_extension(&self, value: bool) {
        let _ = value;
        match self.absent {}
    }

    /// `AppKit.NSSavePanel.isExtensionHidden`.
    #[cfg_attr(rydshift, rydshift_tool::apple(property = "isExtensionHidden"))]
    pub fn is_extension_hidden(&self) -> bool {
        match self.absent {}
    }

    /// Sets `AppKit.NSSavePanel.isExtensionHidden`.
    #[cfg_attr(rydshift, rydshift_tool::apple(property = "isExtensionHidden", set))]
    pub fn set_is_extension_hidden(&self, value: bool) {
        let _ = value;
        match self.absent {}
    }

    /// `AppKit.NSSavePanel.treatsFilePackagesAsDirectories`.
    #[cfg_attr(
        rydshift,
        rydshift_tool::apple(property = "treatsFilePackagesAsDirectories")
    )]
    pub fn treats_file_packages_as_directories(&self) -> bool {
        match self.absent {}
    }

    /// Sets `AppKit.NSSavePanel.treatsFilePackagesAsDirectories`.
    #[cfg_attr(
        rydshift,
        rydshift_tool::apple(property = "treatsFilePackagesAsDirectories", set)
    )]
    pub fn set_treats_file_packages_as_directories(&self, value: bool) {
        let _ = value;
        match self.absent {}
    }

    /// `AppKit.NSSavePanel.prompt`.
    #[cfg_attr(rydshift, rydshift_tool::apple(property = "prompt"))]
    pub fn prompt(&self) -> Option<String> {
        match self.absent {}
    }

    /// Sets `AppKit.NSSavePanel.prompt`.
    #[cfg_attr(rydshift, rydshift_tool::apple(property = "prompt", set))]
    pub fn set_prompt(&self, value: Option<&str>) {
        let _ = value;
        match self.absent {}
    }
}
