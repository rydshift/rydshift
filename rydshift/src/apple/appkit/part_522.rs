// AppKit, the Mac's interface.
//
// Written by `tooling/apple/` from the symbol graphs of Xcode build 17F42's SDKs:
// `pixi run generate:apple` writes it again; never edit it.

impl NsAttributedString {
    /// `Foundation.NSAttributedString.lineBreak(before:within:)`.
    #[cfg_attr(
        rydshift,
        rydshift_tool::apple(method = "lineBreak(before:within:)", module = "AppKit")
    )]
    pub fn line_break(&self, location: isize, a_range: NsRange) -> isize {
        let _ = (location, a_range);
        match self.absent {}
    }

    /// `Foundation.NSAttributedString.lineBreakByHyphenating(before:within:)`.
    #[cfg_attr(
        rydshift,
        rydshift_tool::apple(method = "lineBreakByHyphenating(before:within:)", module = "AppKit")
    )]
    pub fn line_break_by_hyphenating(&self, location: isize, a_range: NsRange) -> isize {
        let _ = (location, a_range);
        match self.absent {}
    }

    /// `Foundation.NSAttributedString.doubleClick(at:)`.
    #[cfg_attr(
        rydshift,
        rydshift_tool::apple(method = "doubleClick(at:)", module = "AppKit")
    )]
    pub fn double_click(&self, location: isize) -> NsRange {
        let _ = location;
        match self.absent {}
    }

    /// `Foundation.NSAttributedString.nextWord(from:forward:)`.
    #[cfg_attr(
        rydshift,
        rydshift_tool::apple(method = "nextWord(from:forward:)", module = "AppKit")
    )]
    pub fn next_word(&self, location: isize, is_forward: bool) -> isize {
        let _ = (location, is_forward);
        match self.absent {}
    }

    /// `Foundation.NSAttributedString.range(of:at:)`.
    #[cfg_attr(
        rydshift,
        rydshift_tool::apple(method = "range(of:at:)", module = "AppKit")
    )]
    pub fn range_of_at_ns_text_block(&self, block: &NsTextBlock, location: isize) -> NsRange {
        let _ = (block, location);
        match self.absent {}
    }

    /// `Foundation.NSAttributedString.range(of:at:)`.
    #[cfg_attr(
        rydshift,
        rydshift_tool::apple(method = "range(of:at:)", module = "AppKit")
    )]
    pub fn range_of_at_ns_text_table(&self, table: &NsTextTable, location: isize) -> NsRange {
        let _ = (table, location);
        match self.absent {}
    }

    /// `Foundation.NSAttributedString.range(of:at:)`.
    #[cfg_attr(
        rydshift,
        rydshift_tool::apple(method = "range(of:at:)", module = "AppKit")
    )]
    pub fn range_of_at_ns_text_list(&self, list: &NsTextList, location: isize) -> NsRange {
        let _ = (list, location);
        match self.absent {}
    }

    /// `Foundation.NSAttributedString.itemNumber(in:at:)`.
    #[cfg_attr(
        rydshift,
        rydshift_tool::apple(method = "itemNumber(in:at:)", module = "AppKit")
    )]
    pub fn item_number(&self, list: &NsTextList, location: isize) -> isize {
        let _ = (list, location);
        match self.absent {}
    }

    /// `Foundation.NSAttributedString.textTypes`.
    #[cfg_attr(
        rydshift,
        rydshift_tool::apple(static_property = "textTypes", module = "AppKit")
    )]
    pub fn text_types(platform: Platform) -> Vec<String> {
        platform.never()
    }

    /// `Foundation.NSAttributedString.textUnfilteredTypes`.
    #[cfg_attr(
        rydshift,
        rydshift_tool::apple(static_property = "textUnfilteredTypes", module = "AppKit")
    )]
    pub fn text_unfiltered_types(platform: Platform) -> Vec<String> {
        platform.never()
    }
}

impl NsAttributedString {
    /// `Foundation.NSAttributedString.containsAttachments`.
    #[cfg_attr(
        rydshift,
        rydshift_tool::apple(property = "containsAttachments", module = "AppKit")
    )]
    pub fn contains_attachments(&self) -> bool {
        match self.absent {}
    }

    /// `Foundation.NSAttributedString.draw(with:options:)`.
    #[cfg_attr(
        rydshift,
        rydshift_tool::apple(method = "draw(with:options:)", module = "AppKit")
    )]
    pub fn draw_with_options(&self, rect: CgRect, options: &NsStringDrawingOptions) {
        let _ = (rect, options);
        match self.absent {}
    }

    /// `Foundation.NSAttributedString.boundingRect(with:options:)`.
    #[cfg_attr(
        rydshift,
        rydshift_tool::apple(method = "boundingRect(with:options:)", module = "AppKit")
    )]
    pub fn bounding_rect_with_options(
        &self,
        size: CgSize,
        options: &NsStringDrawingOptions,
    ) -> CgRect {
        let _ = (size, options);
        match self.absent {}
    }

    /// `Foundation.NSAttributedString.readableTypes(for:)`.
    #[cfg_attr(
        rydshift,
        rydshift_tool::apple(static_method = "readableTypes(for:)", module = "AppKit")
    )]
    pub fn readable_types(
        platform: Platform,
        pasteboard: &NsPasteboard,
    ) -> Vec<NsPasteboardPasteboardType> {
        let _ = pasteboard;
        platform.never()
    }

    /// `Foundation.NSAttributedString.readingOptions(forType:pasteboard:)`.
    #[cfg_attr(
        rydshift,
        rydshift_tool::apple(
            static_method = "readingOptions(forType:pasteboard:)",
            module = "AppKit"
        )
    )]
    pub fn reading_options(
        platform: Platform,
        type_: &NsPasteboardPasteboardType,
        pasteboard: &NsPasteboard,
    ) -> NsPasteboardReadingOptions {
        let _ = (type_, pasteboard);
        platform.never()
    }

    /// `Foundation.NSAttributedString.init(pasteboardPropertyList:ofType:)`.
    #[cfg_attr(
        rydshift,
        rydshift_tool::apple(init = "init(pasteboardPropertyList:ofType:)", module = "AppKit")
    )]
    pub fn with_pasteboard_property_list_of_type(
        platform: Platform,
        property_list: &NsObject,
        type_: &NsPasteboardPasteboardType,
    ) -> Option<NsAttributedString> {
        let _ = (property_list, type_);
        platform.never()
    }

    /// `Foundation.NSAttributedString.writableTypes(for:)`.
    #[cfg_attr(
        rydshift,
        rydshift_tool::apple(method = "writableTypes(for:)", module = "AppKit")
    )]
    pub fn writable_types(&self, pasteboard: &NsPasteboard) -> Vec<NsPasteboardPasteboardType> {
        let _ = pasteboard;
        match self.absent {}
    }

    /// `Foundation.NSAttributedString.writingOptions(forType:pasteboard:)`.
    #[cfg_attr(
        rydshift,
        rydshift_tool::apple(method = "writingOptions(forType:pasteboard:)", module = "AppKit")
    )]
    pub fn writing_options(
        &self,
        type_: &NsPasteboardPasteboardType,
        pasteboard: &NsPasteboard,
    ) -> NsPasteboardWritingOptions {
        let _ = (type_, pasteboard);
        match self.absent {}
    }
}
