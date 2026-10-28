// AppKit, the Mac's interface.
//
// Written by `tooling/apple/` from the symbol graphs of Xcode build 17F42's SDKs:
// `pixi run generate:apple` writes it again; never edit it.

impl NsButton {
    /// `AppKit.NSButton.setButtonType(_:)`.
    #[cfg_attr(rydshift, rydshift_tool::apple(method = "setButtonType(_:)"))]
    pub fn set_button_type(&self, type_: NsButtonButtonType) {
        let _ = type_;
        match self.absent {}
    }

    /// `AppKit.NSButton.title`.
    #[cfg_attr(rydshift, rydshift_tool::apple(property = "title"))]
    pub fn title(&self) -> String {
        match self.absent {}
    }

    /// Sets `AppKit.NSButton.title`.
    #[cfg_attr(rydshift, rydshift_tool::apple(property = "title", set))]
    pub fn set_title(&self, value: &str) {
        let _ = value;
        match self.absent {}
    }

    /// `AppKit.NSButton.attributedTitle`.
    #[cfg_attr(rydshift, rydshift_tool::apple(property = "attributedTitle"))]
    pub fn attributed_title(&self) -> NsAttributedString {
        match self.absent {}
    }

    /// Sets `AppKit.NSButton.attributedTitle`.
    #[cfg_attr(rydshift, rydshift_tool::apple(property = "attributedTitle", set))]
    pub fn set_attributed_title(&self, value: &NsAttributedString) {
        let _ = value;
        match self.absent {}
    }

    /// `AppKit.NSButton.alternateTitle`.
    #[cfg_attr(rydshift, rydshift_tool::apple(property = "alternateTitle"))]
    pub fn alternate_title(&self) -> String {
        match self.absent {}
    }

    /// Sets `AppKit.NSButton.alternateTitle`.
    #[cfg_attr(rydshift, rydshift_tool::apple(property = "alternateTitle", set))]
    pub fn set_alternate_title(&self, value: &str) {
        let _ = value;
        match self.absent {}
    }

    /// `AppKit.NSButton.attributedAlternateTitle`.
    #[cfg_attr(rydshift, rydshift_tool::apple(property = "attributedAlternateTitle"))]
    pub fn attributed_alternate_title(&self) -> NsAttributedString {
        match self.absent {}
    }

    /// Sets `AppKit.NSButton.attributedAlternateTitle`.
    #[cfg_attr(
        rydshift,
        rydshift_tool::apple(property = "attributedAlternateTitle", set)
    )]
    pub fn set_attributed_alternate_title(&self, value: &NsAttributedString) {
        let _ = value;
        match self.absent {}
    }

    /// `AppKit.NSButton.hasDestructiveAction`.
    #[cfg_attr(rydshift, rydshift_tool::apple(property = "hasDestructiveAction"))]
    pub fn has_destructive_action(&self) -> bool {
        match self.absent {}
    }
}

impl NsButton {
    /// Sets `AppKit.NSButton.hasDestructiveAction`.
    #[cfg_attr(rydshift, rydshift_tool::apple(property = "hasDestructiveAction", set))]
    pub fn set_has_destructive_action(&self, value: bool) {
        let _ = value;
        match self.absent {}
    }

    /// `AppKit.NSButton.sound`.
    #[cfg_attr(rydshift, rydshift_tool::apple(property = "sound"))]
    pub fn sound(&self) -> Option<NsSound> {
        match self.absent {}
    }

    /// Sets `AppKit.NSButton.sound`.
    #[cfg_attr(rydshift, rydshift_tool::apple(property = "sound", set))]
    pub fn set_sound(&self, value: Option<&NsSound>) {
        let _ = value;
        match self.absent {}
    }

    /// `AppKit.NSButton.isSpringLoaded`.
    #[cfg_attr(rydshift, rydshift_tool::apple(property = "isSpringLoaded"))]
    pub fn is_spring_loaded(&self) -> bool {
        match self.absent {}
    }

    /// Sets `AppKit.NSButton.isSpringLoaded`.
    #[cfg_attr(rydshift, rydshift_tool::apple(property = "isSpringLoaded", set))]
    pub fn set_is_spring_loaded(&self, value: bool) {
        let _ = value;
        match self.absent {}
    }

    /// `AppKit.NSButton.maxAcceleratorLevel`.
    #[cfg_attr(rydshift, rydshift_tool::apple(property = "maxAcceleratorLevel"))]
    pub fn max_accelerator_level(&self) -> isize {
        match self.absent {}
    }

    /// Sets `AppKit.NSButton.maxAcceleratorLevel`.
    #[cfg_attr(rydshift, rydshift_tool::apple(property = "maxAcceleratorLevel", set))]
    pub fn set_max_accelerator_level(&self, value: isize) {
        let _ = value;
        match self.absent {}
    }

    /// `AppKit.NSButton.setPeriodicDelay(_:interval:)`.
    #[cfg_attr(
        rydshift,
        rydshift_tool::apple(method = "setPeriodicDelay(_:interval:)")
    )]
    pub fn set_periodic_delay(&self, delay: f32, interval: f32) {
        let _ = (delay, interval);
        match self.absent {}
    }

    /// `AppKit.NSButton.bezelStyle`.
    #[cfg_attr(rydshift, rydshift_tool::apple(property = "bezelStyle"))]
    pub fn bezel_style(&self) -> NsButtonBezelStyle {
        match self.absent {}
    }

    /// Sets `AppKit.NSButton.bezelStyle`.
    #[cfg_attr(rydshift, rydshift_tool::apple(property = "bezelStyle", set))]
    pub fn set_bezel_style(&self, value: NsButtonBezelStyle) {
        let _ = value;
        match self.absent {}
    }
}

impl NsButton {
    /// `AppKit.NSButton.isBordered`.
    #[cfg_attr(rydshift, rydshift_tool::apple(property = "isBordered"))]
    pub fn is_bordered(&self) -> bool {
        match self.absent {}
    }

    /// Sets `AppKit.NSButton.isBordered`.
    #[cfg_attr(rydshift, rydshift_tool::apple(property = "isBordered", set))]
    pub fn set_is_bordered(&self, value: bool) {
        let _ = value;
        match self.absent {}
    }

    /// `AppKit.NSButton.isTransparent`.
    #[cfg_attr(rydshift, rydshift_tool::apple(property = "isTransparent"))]
    pub fn is_transparent(&self) -> bool {
        match self.absent {}
    }

    /// Sets `AppKit.NSButton.isTransparent`.
    #[cfg_attr(rydshift, rydshift_tool::apple(property = "isTransparent", set))]
    pub fn set_is_transparent(&self, value: bool) {
        let _ = value;
        match self.absent {}
    }

    /// `AppKit.NSButton.showsBorderOnlyWhileMouseInside`.
    #[cfg_attr(
        rydshift,
        rydshift_tool::apple(property = "showsBorderOnlyWhileMouseInside")
    )]
    pub fn shows_border_only_while_mouse_inside(&self) -> bool {
        match self.absent {}
    }

    /// Sets `AppKit.NSButton.showsBorderOnlyWhileMouseInside`.
    #[cfg_attr(
        rydshift,
        rydshift_tool::apple(property = "showsBorderOnlyWhileMouseInside", set)
    )]
    pub fn set_shows_border_only_while_mouse_inside(&self, value: bool) {
        let _ = value;
        match self.absent {}
    }

    /// `AppKit.NSButton.bezelColor`.
    #[cfg_attr(rydshift, rydshift_tool::apple(property = "bezelColor"))]
    pub fn bezel_color(&self) -> Option<NsColor> {
        match self.absent {}
    }

    /// Sets `AppKit.NSButton.bezelColor`.
    #[cfg_attr(rydshift, rydshift_tool::apple(property = "bezelColor", set))]
    pub fn set_bezel_color(&self, value: Option<&NsColor>) {
        let _ = value;
        match self.absent {}
    }

    /// `AppKit.NSButton.contentTintColor`.
    #[cfg_attr(rydshift, rydshift_tool::apple(property = "contentTintColor"))]
    pub fn content_tint_color(&self) -> Option<NsColor> {
        match self.absent {}
    }

    /// Sets `AppKit.NSButton.contentTintColor`.
    #[cfg_attr(rydshift, rydshift_tool::apple(property = "contentTintColor", set))]
    pub fn set_content_tint_color(&self, value: Option<&NsColor>) {
        let _ = value;
        match self.absent {}
    }
}
