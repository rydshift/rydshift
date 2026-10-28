// AppKit, the Mac's interface.
//
// Written by `tooling/apple/` from the symbol graphs of Xcode build 17F42's SDKs:
// `pixi run generate:apple` writes it again; never edit it.

impl NsExceptionName {
    /// `Foundation.NSExceptionName.appKitIgnoredException`.
    #[cfg_attr(
        rydshift,
        rydshift_tool::apple(static_property = "appKitIgnoredException", module = "AppKit")
    )]
    pub fn app_kit_ignored_exception(platform: Platform) -> NsExceptionName {
        platform.never()
    }

    /// `Foundation.NSExceptionName.badComparisonException`.
    #[cfg_attr(
        rydshift,
        rydshift_tool::apple(static_property = "badComparisonException", module = "AppKit")
    )]
    pub fn bad_comparison_exception(platform: Platform) -> NsExceptionName {
        platform.never()
    }

    /// `Foundation.NSExceptionName.imageCacheException`.
    #[cfg_attr(
        rydshift,
        rydshift_tool::apple(static_property = "imageCacheException", module = "AppKit")
    )]
    pub fn image_cache_exception(platform: Platform) -> NsExceptionName {
        platform.never()
    }

    /// `Foundation.NSExceptionName.nibLoadingException`.
    #[cfg_attr(
        rydshift,
        rydshift_tool::apple(static_property = "nibLoadingException", module = "AppKit")
    )]
    pub fn nib_loading_exception(platform: Platform) -> NsExceptionName {
        platform.never()
    }

    /// `Foundation.NSExceptionName.browserIllegalDelegateException`.
    #[cfg_attr(
        rydshift,
        rydshift_tool::apple(
            static_property = "browserIllegalDelegateException",
            module = "AppKit"
        )
    )]
    pub fn browser_illegal_delegate_exception(platform: Platform) -> NsExceptionName {
        platform.never()
    }

    /// `Foundation.NSExceptionName.printOperationExistsException`.
    #[cfg_attr(
        rydshift,
        rydshift_tool::apple(static_property = "printOperationExistsException", module = "AppKit")
    )]
    pub fn print_operation_exists_exception(platform: Platform) -> NsExceptionName {
        platform.never()
    }
}

impl NsIndexPath {
    /// `Foundation.NSIndexPath.init(forItem:inSection:)`.
    #[cfg_attr(
        rydshift,
        rydshift_tool::apple(init = "init(forItem:inSection:)", module = "AppKit")
    )]
    pub fn with_for_item_in_section(
        platform: Platform,
        item: isize,
        section: isize,
    ) -> NsIndexPath {
        let _ = (item, section);
        platform.never()
    }
}

impl NsItemProvider {
    /// `Foundation.NSItemProvider.sourceFrame`.
    #[cfg_attr(
        rydshift,
        rydshift_tool::apple(property = "sourceFrame", module = "AppKit")
    )]
    pub fn source_frame(&self) -> CgRect {
        match self.absent {}
    }

    /// `Foundation.NSItemProvider.containerFrame`.
    #[cfg_attr(
        rydshift,
        rydshift_tool::apple(property = "containerFrame", module = "AppKit")
    )]
    pub fn container_frame(&self) -> CgRect {
        match self.absent {}
    }
}

impl NsMutableAttributedString {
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
    pub fn apply_font_traits(&self, trait_mask: &NsFontTraitMask, range: NsRange) {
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

    /// `Foundation.NSMutableAttributedString.updateAttachments(fromPath:)`.
    #[cfg_attr(
        rydshift,
        rydshift_tool::apple(method = "updateAttachments(fromPath:)", module = "AppKit")
    )]
    pub fn update_attachments(&self, path: &str) {
        let _ = path;
        match self.absent {}
    }
}

impl NsMutableAttributedString {
    /// `Foundation.NSMutableAttributedString.init(pasteboardPropertyList:ofType:)`.
    #[cfg_attr(
        rydshift,
        rydshift_tool::apple(init = "init(pasteboardPropertyList:ofType:)")
    )]
    pub fn with_pasteboard_property_list_of_type(
        platform: Platform,
        property_list: &NsObject,
        type_: &NsPasteboardPasteboardType,
    ) -> Option<NsMutableAttributedString> {
        let _ = (property_list, type_);
        platform.never()
    }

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
