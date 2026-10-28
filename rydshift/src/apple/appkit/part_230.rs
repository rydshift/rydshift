// AppKit, the Mac's interface.
//
// Written by `tooling/apple/` from the symbol graphs of Xcode build 17F42's SDKs:
// `pixi run generate:apple` writes it again; never edit it.

impl NsLayoutManager {
    /// `AppKit.NSLayoutManager.textContainerChangedTextView(_:)`.
    #[cfg_attr(
        rydshift,
        rydshift_tool::apple(method = "textContainerChangedTextView(_:)")
    )]
    pub fn text_container_changed_text_view(&self, container: &NsTextContainer) {
        let _ = container;
        match self.absent {}
    }

    /// `AppKit.NSLayoutManager.delegate`.
    #[cfg_attr(rydshift, rydshift_tool::apple(property = "delegate"))]
    pub fn delegate(&self) -> Option<AnyNsLayoutManagerDelegate> {
        match self.absent {}
    }

    /// Sets `AppKit.NSLayoutManager.delegate`.
    #[cfg_attr(rydshift, rydshift_tool::apple(property = "delegate", set))]
    pub fn set_delegate(&self, value: Option<&AnyNsLayoutManagerDelegate>) {
        let _ = value;
        match self.absent {}
    }

    /// `AppKit.NSLayoutManager.showsInvisibleCharacters`.
    #[cfg_attr(rydshift, rydshift_tool::apple(property = "showsInvisibleCharacters"))]
    pub fn shows_invisible_characters(&self) -> bool {
        match self.absent {}
    }

    /// Sets `AppKit.NSLayoutManager.showsInvisibleCharacters`.
    #[cfg_attr(
        rydshift,
        rydshift_tool::apple(property = "showsInvisibleCharacters", set)
    )]
    pub fn set_shows_invisible_characters(&self, value: bool) {
        let _ = value;
        match self.absent {}
    }

    /// `AppKit.NSLayoutManager.showsControlCharacters`.
    #[cfg_attr(rydshift, rydshift_tool::apple(property = "showsControlCharacters"))]
    pub fn shows_control_characters(&self) -> bool {
        match self.absent {}
    }

    /// Sets `AppKit.NSLayoutManager.showsControlCharacters`.
    #[cfg_attr(
        rydshift,
        rydshift_tool::apple(property = "showsControlCharacters", set)
    )]
    pub fn set_shows_control_characters(&self, value: bool) {
        let _ = value;
        match self.absent {}
    }

    /// `AppKit.NSLayoutManager.usesDefaultHyphenation`.
    #[cfg_attr(rydshift, rydshift_tool::apple(property = "usesDefaultHyphenation"))]
    pub fn uses_default_hyphenation(&self) -> bool {
        match self.absent {}
    }

    /// Sets `AppKit.NSLayoutManager.usesDefaultHyphenation`.
    #[cfg_attr(
        rydshift,
        rydshift_tool::apple(property = "usesDefaultHyphenation", set)
    )]
    pub fn set_uses_default_hyphenation(&self, value: bool) {
        let _ = value;
        match self.absent {}
    }

    /// `AppKit.NSLayoutManager.usesFontLeading`.
    #[cfg_attr(rydshift, rydshift_tool::apple(property = "usesFontLeading"))]
    pub fn uses_font_leading(&self) -> bool {
        match self.absent {}
    }
}

impl NsLayoutManager {
    /// Sets `AppKit.NSLayoutManager.usesFontLeading`.
    #[cfg_attr(rydshift, rydshift_tool::apple(property = "usesFontLeading", set))]
    pub fn set_uses_font_leading(&self, value: bool) {
        let _ = value;
        match self.absent {}
    }

    /// `AppKit.NSLayoutManager.allowsNonContiguousLayout`.
    #[cfg_attr(rydshift, rydshift_tool::apple(property = "allowsNonContiguousLayout"))]
    pub fn allows_non_contiguous_layout(&self) -> bool {
        match self.absent {}
    }

    /// Sets `AppKit.NSLayoutManager.allowsNonContiguousLayout`.
    #[cfg_attr(
        rydshift,
        rydshift_tool::apple(property = "allowsNonContiguousLayout", set)
    )]
    pub fn set_allows_non_contiguous_layout(&self, value: bool) {
        let _ = value;
        match self.absent {}
    }

    /// `AppKit.NSLayoutManager.hasNonContiguousLayout`.
    #[cfg_attr(rydshift, rydshift_tool::apple(property = "hasNonContiguousLayout"))]
    pub fn has_non_contiguous_layout(&self) -> bool {
        match self.absent {}
    }

    /// `AppKit.NSLayoutManager.limitsLayoutForSuspiciousContents`.
    #[cfg_attr(
        rydshift,
        rydshift_tool::apple(property = "limitsLayoutForSuspiciousContents")
    )]
    pub fn limits_layout_for_suspicious_contents(&self) -> bool {
        match self.absent {}
    }

    /// Sets `AppKit.NSLayoutManager.limitsLayoutForSuspiciousContents`.
    #[cfg_attr(
        rydshift,
        rydshift_tool::apple(property = "limitsLayoutForSuspiciousContents", set)
    )]
    pub fn set_limits_layout_for_suspicious_contents(&self, value: bool) {
        let _ = value;
        match self.absent {}
    }

    /// `AppKit.NSLayoutManager.backgroundLayoutEnabled`.
    #[cfg_attr(rydshift, rydshift_tool::apple(property = "backgroundLayoutEnabled"))]
    pub fn background_layout_enabled(&self) -> bool {
        match self.absent {}
    }

    /// Sets `AppKit.NSLayoutManager.backgroundLayoutEnabled`.
    #[cfg_attr(
        rydshift,
        rydshift_tool::apple(property = "backgroundLayoutEnabled", set)
    )]
    pub fn set_background_layout_enabled(&self, value: bool) {
        let _ = value;
        match self.absent {}
    }

    /// `AppKit.NSLayoutManager.defaultAttachmentScaling`.
    #[cfg_attr(rydshift, rydshift_tool::apple(property = "defaultAttachmentScaling"))]
    pub fn default_attachment_scaling(&self) -> NsImageScaling {
        match self.absent {}
    }

    /// Sets `AppKit.NSLayoutManager.defaultAttachmentScaling`.
    #[cfg_attr(
        rydshift,
        rydshift_tool::apple(property = "defaultAttachmentScaling", set)
    )]
    pub fn set_default_attachment_scaling(&self, value: NsImageScaling) {
        let _ = value;
        match self.absent {}
    }
}
