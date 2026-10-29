// AppKit, the Mac's interface.
//
// Written by `tooling/apple/` from the symbol graphs of Xcode build 17F42's SDKs:
// `pixi run generate:apple` writes it again; never edit it.

impl NsMutableAttributedString {
    /// `Foundation.NSMutableAttributedString.updateAttachments(fromPath:)`.
    #[cfg_attr(
        rydshift,
        rydshift_tool::apple(method = "updateAttachments(fromPath:)", module = "AppKit")
    )]
    pub fn update_attachments(&self, path: &str) {
        let _ = path;
        match self.absent {}
    }

    /// `Foundation.NSMutableAttributedString.fixFontAttribute(in:)`.
    #[cfg_attr(
        rydshift,
        rydshift_tool::apple(method = "fixFontAttribute(in:)", module = "AppKit")
    )]
    pub fn fix_font_attribute(&self, range: NsRange) {
        let _ = range;
        match self.absent {}
    }

    /// `Foundation.NSMutableAttributedString.fixParagraphStyleAttribute(in:)`.
    #[cfg_attr(
        rydshift,
        rydshift_tool::apple(method = "fixParagraphStyleAttribute(in:)", module = "AppKit")
    )]
    pub fn fix_paragraph_style_attribute(&self, range: NsRange) {
        let _ = range;
        match self.absent {}
    }

    /// `Foundation.NSMutableAttributedString.fixAttachmentAttribute(in:)`.
    #[cfg_attr(
        rydshift,
        rydshift_tool::apple(method = "fixAttachmentAttribute(in:)", module = "AppKit")
    )]
    pub fn fix_attachment_attribute(&self, range: NsRange) {
        let _ = range;
        match self.absent {}
    }

    /// `Foundation.NSMutableAttributedString.superscriptRange(_:)`.
    #[cfg_attr(
        rydshift,
        rydshift_tool::apple(method = "superscriptRange(_:)", module = "AppKit")
    )]
    pub fn superscript_range(&self, range: NsRange) {
        let _ = range;
        match self.absent {}
    }

    /// `Foundation.NSMutableAttributedString.subscriptRange(_:)`.
    #[cfg_attr(
        rydshift,
        rydshift_tool::apple(method = "subscriptRange(_:)", module = "AppKit")
    )]
    pub fn subscript_range(&self, range: NsRange) {
        let _ = range;
        match self.absent {}
    }

    /// `Foundation.NSMutableAttributedString.unscriptRange(_:)`.
    #[cfg_attr(
        rydshift,
        rydshift_tool::apple(method = "unscriptRange(_:)", module = "AppKit")
    )]
    pub fn unscript_range(&self, range: NsRange) {
        let _ = range;
        match self.absent {}
    }

    /// `Foundation.NSMutableAttributedString.applyFontTraits(_:range:)`.
    #[cfg_attr(
        rydshift,
        rydshift_tool::apple(method = "applyFontTraits(_:range:)", module = "AppKit")
    )]
    pub fn apply_font_traits(&self, trait_mask: NsFontTraitMask, range: NsRange) {
        let _ = (trait_mask, range);
        match self.absent {}
    }

    /// `Foundation.NSMutableAttributedString.setAlignment(_:range:)`.
    #[cfg_attr(
        rydshift,
        rydshift_tool::apple(method = "setAlignment(_:range:)", module = "AppKit")
    )]
    pub fn set_alignment(&self, alignment: NsTextAlignment, range: NsRange) {
        let _ = (alignment, range);
        match self.absent {}
    }

    /// `Foundation.NSMutableAttributedString.setBaseWritingDirection(_:range:)`.
    #[cfg_attr(
        rydshift,
        rydshift_tool::apple(method = "setBaseWritingDirection(_:range:)", module = "AppKit")
    )]
    pub fn set_base_writing_direction(
        &self,
        writing_direction: NsWritingDirection,
        range: NsRange,
    ) {
        let _ = (writing_direction, range);
        match self.absent {}
    }
}

impl NsMutableAttributedString {
    /// `Foundation.NSMutableAttributedString.init(attachment:)`.
    #[cfg_attr(rydshift, rydshift_tool::apple(init = "init(attachment:)"))]
    pub fn with_attachment(
        platform: Platform,
        attachment: &NsTextAttachment,
    ) -> NsMutableAttributedString {
        let _ = attachment;
        platform.never()
    }
}

impl NsNotificationName {
    /// `Foundation.NSNotification.Name.NSApplicationProtectedDataWillBecomeUnavailable`.
    #[cfg_attr(
        rydshift,
        rydshift_tool::apple(
            static_property = "NSApplicationProtectedDataWillBecomeUnavailable",
            module = "AppKit"
        )
    )]
    pub fn ns_application_protected_data_will_become_unavailable(
        platform: Platform,
    ) -> NsNotificationName {
        platform.never()
    }

    /// `Foundation.NSNotification.Name.NSApplicationProtectedDataDidBecomeAvailable`.
    #[cfg_attr(
        rydshift,
        rydshift_tool::apple(
            static_property = "NSApplicationProtectedDataDidBecomeAvailable",
            module = "AppKit"
        )
    )]
    pub fn ns_application_protected_data_did_become_available(
        platform: Platform,
    ) -> NsNotificationName {
        platform.never()
    }

    /// `Foundation.NSNotification.Name.NSApplicationShouldBeginSuppressingHighDynamicRangeContent`.
    #[cfg_attr(
        rydshift,
        rydshift_tool::apple(
            static_property = "NSApplicationShouldBeginSuppressingHighDynamicRangeContent",
            available = "macOS 26.0",
            module = "AppKit"
        )
    )]
    pub fn ns_application_should_begin_suppressing_high_dynamic_range_content(
        platform: Platform,
        since: SinceMacos26_0,
    ) -> NsNotificationName {
        let _ = since;
        platform.never()
    }

    /// `Foundation.NSNotification.Name.NSApplicationShouldEndSuppressingHighDynamicRangeContent`.
    #[cfg_attr(
        rydshift,
        rydshift_tool::apple(
            static_property = "NSApplicationShouldEndSuppressingHighDynamicRangeContent",
            available = "macOS 26.0",
            module = "AppKit"
        )
    )]
    pub fn ns_application_should_end_suppressing_high_dynamic_range_content(
        platform: Platform,
        since: SinceMacos26_0,
    ) -> NsNotificationName {
        let _ = since;
        platform.never()
    }

    /// `Foundation.NSNotification.Name.NSSpellCheckerDidChangeAutomaticInlinePrediction`.
    #[cfg_attr(
        rydshift,
        rydshift_tool::apple(
            static_property = "NSSpellCheckerDidChangeAutomaticInlinePrediction",
            module = "AppKit"
        )
    )]
    pub fn ns_spell_checker_did_change_automatic_inline_prediction(
        platform: Platform,
    ) -> NsNotificationName {
        platform.never()
    }
}
