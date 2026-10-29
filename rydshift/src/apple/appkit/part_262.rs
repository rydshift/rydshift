// AppKit, the Mac's interface.
//
// Written by `tooling/apple/` from the symbol graphs of Xcode build 17F42's SDKs:
// `pixi run generate:apple` writes it again; never edit it.

impl NsMenuItem {
    /// Sets `AppKit.NSMenuItem.submenu`.
    #[cfg_attr(rydshift, rydshift_tool::apple(property = "submenu", set))]
    pub fn set_submenu(&self, value: Option<&NsMenu>) {
        let _ = value;
        match self.absent {}
    }

    /// `AppKit.NSMenuItem.parent`.
    #[cfg_attr(rydshift, rydshift_tool::apple(property = "parent"))]
    pub fn parent(&self) -> Option<NsMenuItem> {
        match self.absent {}
    }

    /// `AppKit.NSMenuItem.title`.
    #[cfg_attr(rydshift, rydshift_tool::apple(property = "title"))]
    pub fn title(&self) -> String {
        match self.absent {}
    }

    /// Sets `AppKit.NSMenuItem.title`.
    #[cfg_attr(rydshift, rydshift_tool::apple(property = "title", set))]
    pub fn set_title(&self, value: &str) {
        let _ = value;
        match self.absent {}
    }

    /// `AppKit.NSMenuItem.attributedTitle`.
    #[cfg_attr(rydshift, rydshift_tool::apple(property = "attributedTitle"))]
    pub fn attributed_title(&self) -> Option<NsAttributedString> {
        match self.absent {}
    }

    /// Sets `AppKit.NSMenuItem.attributedTitle`.
    #[cfg_attr(rydshift, rydshift_tool::apple(property = "attributedTitle", set))]
    pub fn set_attributed_title(&self, value: Option<&NsAttributedString>) {
        let _ = value;
        match self.absent {}
    }

    /// `AppKit.NSMenuItem.subtitle`.
    #[cfg_attr(rydshift, rydshift_tool::apple(property = "subtitle"))]
    pub fn subtitle(&self) -> Option<String> {
        match self.absent {}
    }

    /// Sets `AppKit.NSMenuItem.subtitle`.
    #[cfg_attr(rydshift, rydshift_tool::apple(property = "subtitle", set))]
    pub fn set_subtitle(&self, value: Option<&str>) {
        let _ = value;
        match self.absent {}
    }

    /// `AppKit.NSMenuItem.isSeparatorItem`.
    #[cfg_attr(rydshift, rydshift_tool::apple(property = "isSeparatorItem"))]
    pub fn is_separator_item(&self) -> bool {
        match self.absent {}
    }

    /// `AppKit.NSMenuItem.isSectionHeader`.
    #[cfg_attr(rydshift, rydshift_tool::apple(property = "isSectionHeader"))]
    pub fn is_section_header(&self) -> bool {
        match self.absent {}
    }
}

impl NsMenuItem {
    /// `AppKit.NSMenuItem.keyEquivalent`.
    #[cfg_attr(rydshift, rydshift_tool::apple(property = "keyEquivalent"))]
    pub fn key_equivalent(&self) -> String {
        match self.absent {}
    }

    /// Sets `AppKit.NSMenuItem.keyEquivalent`.
    #[cfg_attr(rydshift, rydshift_tool::apple(property = "keyEquivalent", set))]
    pub fn set_key_equivalent(&self, value: &str) {
        let _ = value;
        match self.absent {}
    }

    /// `AppKit.NSMenuItem.keyEquivalentModifierMask`.
    #[cfg_attr(rydshift, rydshift_tool::apple(property = "keyEquivalentModifierMask"))]
    pub fn key_equivalent_modifier_mask(&self) -> NsEventModifierFlags {
        match self.absent {}
    }

    /// Sets `AppKit.NSMenuItem.keyEquivalentModifierMask`.
    #[cfg_attr(
        rydshift,
        rydshift_tool::apple(property = "keyEquivalentModifierMask", set)
    )]
    pub fn set_key_equivalent_modifier_mask(&self, value: NsEventModifierFlags) {
        let _ = value;
        match self.absent {}
    }

    /// `AppKit.NSMenuItem.userKeyEquivalent`.
    #[cfg_attr(rydshift, rydshift_tool::apple(property = "userKeyEquivalent"))]
    pub fn user_key_equivalent(&self) -> String {
        match self.absent {}
    }

    /// `AppKit.NSMenuItem.allowsKeyEquivalentWhenHidden`.
    #[cfg_attr(
        rydshift,
        rydshift_tool::apple(property = "allowsKeyEquivalentWhenHidden")
    )]
    pub fn allows_key_equivalent_when_hidden(&self) -> bool {
        match self.absent {}
    }

    /// Sets `AppKit.NSMenuItem.allowsKeyEquivalentWhenHidden`.
    #[cfg_attr(
        rydshift,
        rydshift_tool::apple(property = "allowsKeyEquivalentWhenHidden", set)
    )]
    pub fn set_allows_key_equivalent_when_hidden(&self, value: bool) {
        let _ = value;
        match self.absent {}
    }

    /// `AppKit.NSMenuItem.allowsAutomaticKeyEquivalentLocalization`.
    #[cfg_attr(
        rydshift,
        rydshift_tool::apple(property = "allowsAutomaticKeyEquivalentLocalization")
    )]
    pub fn allows_automatic_key_equivalent_localization(&self) -> bool {
        match self.absent {}
    }

    /// Sets `AppKit.NSMenuItem.allowsAutomaticKeyEquivalentLocalization`.
    #[cfg_attr(
        rydshift,
        rydshift_tool::apple(property = "allowsAutomaticKeyEquivalentLocalization", set)
    )]
    pub fn set_allows_automatic_key_equivalent_localization(&self, value: bool) {
        let _ = value;
        match self.absent {}
    }

    /// `AppKit.NSMenuItem.allowsAutomaticKeyEquivalentMirroring`.
    #[cfg_attr(
        rydshift,
        rydshift_tool::apple(property = "allowsAutomaticKeyEquivalentMirroring")
    )]
    pub fn allows_automatic_key_equivalent_mirroring(&self) -> bool {
        match self.absent {}
    }
}

impl NsMenuItem {
    /// Sets `AppKit.NSMenuItem.allowsAutomaticKeyEquivalentMirroring`.
    #[cfg_attr(
        rydshift,
        rydshift_tool::apple(property = "allowsAutomaticKeyEquivalentMirroring", set)
    )]
    pub fn set_allows_automatic_key_equivalent_mirroring(&self, value: bool) {
        let _ = value;
        match self.absent {}
    }

    /// `AppKit.NSMenuItem.image`.
    #[cfg_attr(rydshift, rydshift_tool::apple(property = "image"))]
    pub fn image(&self) -> Option<NsImage> {
        match self.absent {}
    }

    /// Sets `AppKit.NSMenuItem.image`.
    #[cfg_attr(rydshift, rydshift_tool::apple(property = "image", set))]
    pub fn set_image(&self, value: Option<&NsImage>) {
        let _ = value;
        match self.absent {}
    }

    /// `AppKit.NSMenuItem.state`.
    #[cfg_attr(rydshift, rydshift_tool::apple(property = "state"))]
    pub fn state(&self) -> NsControlStateValue {
        match self.absent {}
    }

    /// Sets `AppKit.NSMenuItem.state`.
    #[cfg_attr(rydshift, rydshift_tool::apple(property = "state", set))]
    pub fn set_state(&self, value: &NsControlStateValue) {
        let _ = value;
        match self.absent {}
    }

    /// `AppKit.NSMenuItem.onStateImage`.
    #[cfg_attr(rydshift, rydshift_tool::apple(property = "onStateImage"))]
    pub fn on_state_image(&self) -> Option<NsImage> {
        match self.absent {}
    }

    /// Sets `AppKit.NSMenuItem.onStateImage`.
    #[cfg_attr(rydshift, rydshift_tool::apple(property = "onStateImage", set))]
    pub fn set_on_state_image(&self, value: Option<&NsImage>) {
        let _ = value;
        match self.absent {}
    }

    /// `AppKit.NSMenuItem.offStateImage`.
    #[cfg_attr(rydshift, rydshift_tool::apple(property = "offStateImage"))]
    pub fn off_state_image(&self) -> Option<NsImage> {
        match self.absent {}
    }

    /// Sets `AppKit.NSMenuItem.offStateImage`.
    #[cfg_attr(rydshift, rydshift_tool::apple(property = "offStateImage", set))]
    pub fn set_off_state_image(&self, value: Option<&NsImage>) {
        let _ = value;
        match self.absent {}
    }

    /// `AppKit.NSMenuItem.mixedStateImage`.
    #[cfg_attr(rydshift, rydshift_tool::apple(property = "mixedStateImage"))]
    pub fn mixed_state_image(&self) -> Option<NsImage> {
        match self.absent {}
    }
}
