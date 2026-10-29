// AppKit, the Mac's interface.
//
// Written by `tooling/apple/` from the symbol graphs of Xcode build 17F42's SDKs:
// `pixi run generate:apple` writes it again; never edit it.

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

impl NsButton {
    /// `AppKit.NSButton.image`.
    #[cfg_attr(rydshift, rydshift_tool::apple(property = "image"))]
    pub fn image(&self) -> Option<NsImage> {
        match self.absent {}
    }

    /// Sets `AppKit.NSButton.image`.
    #[cfg_attr(rydshift, rydshift_tool::apple(property = "image", set))]
    pub fn set_image(&self, value: Option<&NsImage>) {
        let _ = value;
        match self.absent {}
    }

    /// `AppKit.NSButton.alternateImage`.
    #[cfg_attr(rydshift, rydshift_tool::apple(property = "alternateImage"))]
    pub fn alternate_image(&self) -> Option<NsImage> {
        match self.absent {}
    }

    /// Sets `AppKit.NSButton.alternateImage`.
    #[cfg_attr(rydshift, rydshift_tool::apple(property = "alternateImage", set))]
    pub fn set_alternate_image(&self, value: Option<&NsImage>) {
        let _ = value;
        match self.absent {}
    }

    /// `AppKit.NSButton.imagePosition`.
    #[cfg_attr(rydshift, rydshift_tool::apple(property = "imagePosition"))]
    pub fn image_position(&self) -> NsControlImagePosition {
        match self.absent {}
    }

    /// Sets `AppKit.NSButton.imagePosition`.
    #[cfg_attr(rydshift, rydshift_tool::apple(property = "imagePosition", set))]
    pub fn set_image_position(&self, value: NsControlImagePosition) {
        let _ = value;
        match self.absent {}
    }

    /// `AppKit.NSButton.imageScaling`.
    #[cfg_attr(rydshift, rydshift_tool::apple(property = "imageScaling"))]
    pub fn image_scaling(&self) -> NsImageScaling {
        match self.absent {}
    }

    /// Sets `AppKit.NSButton.imageScaling`.
    #[cfg_attr(rydshift, rydshift_tool::apple(property = "imageScaling", set))]
    pub fn set_image_scaling(&self, value: NsImageScaling) {
        let _ = value;
        match self.absent {}
    }

    /// `AppKit.NSButton.imageHugsTitle`.
    #[cfg_attr(rydshift, rydshift_tool::apple(property = "imageHugsTitle"))]
    pub fn image_hugs_title(&self) -> bool {
        match self.absent {}
    }

    /// Sets `AppKit.NSButton.imageHugsTitle`.
    #[cfg_attr(rydshift, rydshift_tool::apple(property = "imageHugsTitle", set))]
    pub fn set_image_hugs_title(&self, value: bool) {
        let _ = value;
        match self.absent {}
    }
}

impl NsButton {
    /// `AppKit.NSButton.symbolConfiguration`.
    #[cfg_attr(rydshift, rydshift_tool::apple(property = "symbolConfiguration"))]
    pub fn symbol_configuration(&self) -> Option<NsImageSymbolConfiguration> {
        match self.absent {}
    }

    /// Sets `AppKit.NSButton.symbolConfiguration`.
    #[cfg_attr(rydshift, rydshift_tool::apple(property = "symbolConfiguration", set))]
    pub fn set_symbol_configuration(&self, value: Option<&NsImageSymbolConfiguration>) {
        let _ = value;
        match self.absent {}
    }

    /// `AppKit.NSButton.state`.
    #[cfg_attr(rydshift, rydshift_tool::apple(property = "state"))]
    pub fn state(&self) -> NsControlStateValue {
        match self.absent {}
    }

    /// Sets `AppKit.NSButton.state`.
    #[cfg_attr(rydshift, rydshift_tool::apple(property = "state", set))]
    pub fn set_state(&self, value: &NsControlStateValue) {
        let _ = value;
        match self.absent {}
    }

    /// `AppKit.NSButton.allowsMixedState`.
    #[cfg_attr(rydshift, rydshift_tool::apple(property = "allowsMixedState"))]
    pub fn allows_mixed_state(&self) -> bool {
        match self.absent {}
    }

    /// Sets `AppKit.NSButton.allowsMixedState`.
    #[cfg_attr(rydshift, rydshift_tool::apple(property = "allowsMixedState", set))]
    pub fn set_allows_mixed_state(&self, value: bool) {
        let _ = value;
        match self.absent {}
    }

    /// `AppKit.NSButton.setNextState()`.
    #[cfg_attr(rydshift, rydshift_tool::apple(method = "setNextState()"))]
    pub fn set_next_state(&self) {
        match self.absent {}
    }

    /// `AppKit.NSButton.highlight(_:)`.
    #[cfg_attr(rydshift, rydshift_tool::apple(method = "highlight(_:)"))]
    pub fn highlight(&self, flag: bool) {
        let _ = flag;
        match self.absent {}
    }

    /// `AppKit.NSButton.keyEquivalent`.
    #[cfg_attr(rydshift, rydshift_tool::apple(property = "keyEquivalent"))]
    pub fn key_equivalent(&self) -> String {
        match self.absent {}
    }

    /// Sets `AppKit.NSButton.keyEquivalent`.
    #[cfg_attr(rydshift, rydshift_tool::apple(property = "keyEquivalent", set))]
    pub fn set_key_equivalent(&self, value: &str) {
        let _ = value;
        match self.absent {}
    }
}
