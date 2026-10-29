// AppKit, the Mac's interface.
//
// Written by `tooling/apple/` from the symbol graphs of Xcode build 17F42's SDKs:
// `pixi run generate:apple` writes it again; never edit it.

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

    /// `AppKit.NSSavePanel.delegate`.
    #[cfg_attr(rydshift, rydshift_tool::apple(property = "delegate"))]
    pub fn delegate(&self) -> Option<AnyNsOpenSavePanelDelegate> {
        match self.absent {}
    }
}

impl NsSavePanel {
    /// Sets `AppKit.NSSavePanel.delegate`.
    #[cfg_attr(rydshift, rydshift_tool::apple(property = "delegate", set))]
    pub fn set_delegate(&self, value: Option<&AnyNsOpenSavePanelDelegate>) {
        let _ = value;
        match self.absent {}
    }

    /// `AppKit.NSSavePanel.isExpanded`.
    #[cfg_attr(rydshift, rydshift_tool::apple(property = "isExpanded"))]
    pub fn is_expanded(&self) -> bool {
        match self.absent {}
    }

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
}

impl NsSavePanel {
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

    /// `AppKit.NSSavePanel.title`.
    #[cfg_attr(rydshift, rydshift_tool::apple(property = "title"))]
    pub fn title(&self) -> Option<String> {
        match self.absent {}
    }

    /// Sets `AppKit.NSSavePanel.title`.
    #[cfg_attr(rydshift, rydshift_tool::apple(property = "title", set))]
    pub fn set_title(&self, value: Option<&str>) {
        let _ = value;
        match self.absent {}
    }

    /// `AppKit.NSSavePanel.nameFieldLabel`.
    #[cfg_attr(rydshift, rydshift_tool::apple(property = "nameFieldLabel"))]
    pub fn name_field_label(&self) -> Option<String> {
        match self.absent {}
    }

    /// Sets `AppKit.NSSavePanel.nameFieldLabel`.
    #[cfg_attr(rydshift, rydshift_tool::apple(property = "nameFieldLabel", set))]
    pub fn set_name_field_label(&self, value: Option<&str>) {
        let _ = value;
        match self.absent {}
    }

    /// `AppKit.NSSavePanel.nameFieldStringValue`.
    #[cfg_attr(rydshift, rydshift_tool::apple(property = "nameFieldStringValue"))]
    pub fn name_field_string_value(&self) -> String {
        match self.absent {}
    }

    /// Sets `AppKit.NSSavePanel.nameFieldStringValue`.
    #[cfg_attr(rydshift, rydshift_tool::apple(property = "nameFieldStringValue", set))]
    pub fn set_name_field_string_value(&self, value: &str) {
        let _ = value;
        match self.absent {}
    }

    /// `AppKit.NSSavePanel.message`.
    #[cfg_attr(rydshift, rydshift_tool::apple(property = "message"))]
    pub fn message(&self) -> Option<String> {
        match self.absent {}
    }

    /// Sets `AppKit.NSSavePanel.message`.
    #[cfg_attr(rydshift, rydshift_tool::apple(property = "message", set))]
    pub fn set_message(&self, value: Option<&str>) {
        let _ = value;
        match self.absent {}
    }
}
