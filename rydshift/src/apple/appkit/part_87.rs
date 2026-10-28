// AppKit, the Mac's interface.
//
// Written by `tooling/apple/` from the symbol graphs of Xcode build 17F42's SDKs:
// `pixi run generate:apple` writes it again; never edit it.

impl NsButtonCell {
    /// `AppKit.NSButtonCell.init(textCell:)`.
    #[cfg_attr(rydshift, rydshift_tool::apple(init = "init(textCell:)"))]
    pub fn with_text_cell(main: MainThread, string: &str) -> NsButtonCell {
        let _ = string;
        main.never()
    }

    /// `AppKit.NSButtonCell.init(imageCell:)`.
    #[cfg_attr(rydshift, rydshift_tool::apple(init = "init(imageCell:)"))]
    pub fn with_image_cell(main: MainThread, image: Option<&NsImage>) -> NsButtonCell {
        let _ = image;
        main.never()
    }

    /// `AppKit.NSButtonCell.init(coder:)`.
    #[cfg_attr(rydshift, rydshift_tool::apple(init = "init(coder:)"))]
    pub fn with_coder(main: MainThread, coder: &NsCoder) -> NsButtonCell {
        let _ = coder;
        main.never()
    }

    /// `AppKit.NSButtonCell.bezelStyle`.
    #[cfg_attr(rydshift, rydshift_tool::apple(property = "bezelStyle"))]
    pub fn bezel_style(&self) -> NsButtonBezelStyle {
        match self.absent {}
    }

    /// Sets `AppKit.NSButtonCell.bezelStyle`.
    #[cfg_attr(rydshift, rydshift_tool::apple(property = "bezelStyle", set))]
    pub fn set_bezel_style(&self, value: NsButtonBezelStyle) {
        let _ = value;
        match self.absent {}
    }

    /// `AppKit.NSButtonCell.setButtonType(_:)`.
    #[cfg_attr(rydshift, rydshift_tool::apple(method = "setButtonType(_:)"))]
    pub fn set_button_type(&self, type_: NsButtonButtonType) {
        let _ = type_;
        match self.absent {}
    }

    /// `AppKit.NSButtonCell.highlightsBy`.
    #[cfg_attr(rydshift, rydshift_tool::apple(property = "highlightsBy"))]
    pub fn highlights_by(&self) -> NsCellStyleMask {
        match self.absent {}
    }

    /// Sets `AppKit.NSButtonCell.highlightsBy`.
    #[cfg_attr(rydshift, rydshift_tool::apple(property = "highlightsBy", set))]
    pub fn set_highlights_by(&self, value: NsCellStyleMask) {
        let _ = value;
        match self.absent {}
    }

    /// `AppKit.NSButtonCell.showsStateBy`.
    #[cfg_attr(rydshift, rydshift_tool::apple(property = "showsStateBy"))]
    pub fn shows_state_by(&self) -> NsCellStyleMask {
        match self.absent {}
    }

    /// Sets `AppKit.NSButtonCell.showsStateBy`.
    #[cfg_attr(rydshift, rydshift_tool::apple(property = "showsStateBy", set))]
    pub fn set_shows_state_by(&self, value: NsCellStyleMask) {
        let _ = value;
        match self.absent {}
    }
}

impl NsButtonCell {
    /// `AppKit.NSButtonCell.title`.
    #[cfg_attr(rydshift, rydshift_tool::apple(property = "title"))]
    pub fn title(&self) -> Option<String> {
        match self.absent {}
    }

    /// Sets `AppKit.NSButtonCell.title`.
    #[cfg_attr(rydshift, rydshift_tool::apple(property = "title", set))]
    pub fn set_title(&self, value: Option<&str>) {
        let _ = value;
        match self.absent {}
    }

    /// `AppKit.NSButtonCell.attributedTitle`.
    #[cfg_attr(rydshift, rydshift_tool::apple(property = "attributedTitle"))]
    pub fn attributed_title(&self) -> NsAttributedString {
        match self.absent {}
    }

    /// Sets `AppKit.NSButtonCell.attributedTitle`.
    #[cfg_attr(rydshift, rydshift_tool::apple(property = "attributedTitle", set))]
    pub fn set_attributed_title(&self, value: &NsAttributedString) {
        let _ = value;
        match self.absent {}
    }

    /// `AppKit.NSButtonCell.alternateTitle`.
    #[cfg_attr(rydshift, rydshift_tool::apple(property = "alternateTitle"))]
    pub fn alternate_title(&self) -> String {
        match self.absent {}
    }

    /// Sets `AppKit.NSButtonCell.alternateTitle`.
    #[cfg_attr(rydshift, rydshift_tool::apple(property = "alternateTitle", set))]
    pub fn set_alternate_title(&self, value: &str) {
        let _ = value;
        match self.absent {}
    }

    /// `AppKit.NSButtonCell.attributedAlternateTitle`.
    #[cfg_attr(rydshift, rydshift_tool::apple(property = "attributedAlternateTitle"))]
    pub fn attributed_alternate_title(&self) -> NsAttributedString {
        match self.absent {}
    }

    /// Sets `AppKit.NSButtonCell.attributedAlternateTitle`.
    #[cfg_attr(
        rydshift,
        rydshift_tool::apple(property = "attributedAlternateTitle", set)
    )]
    pub fn set_attributed_alternate_title(&self, value: &NsAttributedString) {
        let _ = value;
        match self.absent {}
    }

    /// `AppKit.NSButtonCell.alternateImage`.
    #[cfg_attr(rydshift, rydshift_tool::apple(property = "alternateImage"))]
    pub fn alternate_image(&self) -> Option<NsImage> {
        match self.absent {}
    }

    /// Sets `AppKit.NSButtonCell.alternateImage`.
    #[cfg_attr(rydshift, rydshift_tool::apple(property = "alternateImage", set))]
    pub fn set_alternate_image(&self, value: Option<&NsImage>) {
        let _ = value;
        match self.absent {}
    }
}

impl NsButtonCell {
    /// `AppKit.NSButtonCell.imagePosition`.
    #[cfg_attr(rydshift, rydshift_tool::apple(property = "imagePosition"))]
    pub fn image_position(&self) -> NsControlImagePosition {
        match self.absent {}
    }

    /// Sets `AppKit.NSButtonCell.imagePosition`.
    #[cfg_attr(rydshift, rydshift_tool::apple(property = "imagePosition", set))]
    pub fn set_image_position(&self, value: NsControlImagePosition) {
        let _ = value;
        match self.absent {}
    }

    /// `AppKit.NSButtonCell.imageScaling`.
    #[cfg_attr(rydshift, rydshift_tool::apple(property = "imageScaling"))]
    pub fn image_scaling(&self) -> NsImageScaling {
        match self.absent {}
    }

    /// Sets `AppKit.NSButtonCell.imageScaling`.
    #[cfg_attr(rydshift, rydshift_tool::apple(property = "imageScaling", set))]
    pub fn set_image_scaling(&self, value: NsImageScaling) {
        let _ = value;
        match self.absent {}
    }

    /// `AppKit.NSButtonCell.keyEquivalent`.
    #[cfg_attr(rydshift, rydshift_tool::apple(property = "keyEquivalent"))]
    pub fn key_equivalent(&self) -> String {
        match self.absent {}
    }

    /// Sets `AppKit.NSButtonCell.keyEquivalent`.
    #[cfg_attr(rydshift, rydshift_tool::apple(property = "keyEquivalent", set))]
    pub fn set_key_equivalent(&self, value: &str) {
        let _ = value;
        match self.absent {}
    }

    /// `AppKit.NSButtonCell.keyEquivalentModifierMask`.
    #[cfg_attr(rydshift, rydshift_tool::apple(property = "keyEquivalentModifierMask"))]
    pub fn key_equivalent_modifier_mask(&self) -> NsEventModifierFlags {
        match self.absent {}
    }

    /// Sets `AppKit.NSButtonCell.keyEquivalentModifierMask`.
    #[cfg_attr(
        rydshift,
        rydshift_tool::apple(property = "keyEquivalentModifierMask", set)
    )]
    pub fn set_key_equivalent_modifier_mask(&self, value: NsEventModifierFlags) {
        let _ = value;
        match self.absent {}
    }

    /// `AppKit.NSButtonCell.isTransparent`.
    #[cfg_attr(rydshift, rydshift_tool::apple(property = "isTransparent"))]
    pub fn is_transparent(&self) -> bool {
        match self.absent {}
    }

    /// Sets `AppKit.NSButtonCell.isTransparent`.
    #[cfg_attr(rydshift, rydshift_tool::apple(property = "isTransparent", set))]
    pub fn set_is_transparent(&self, value: bool) {
        let _ = value;
        match self.absent {}
    }
}
