// AppKit, the Mac's interface.
//
// Written by `tooling/apple/` from the symbol graphs of Xcode build 17F42's SDKs:
// `pixi run generate:apple` writes it again; never edit it.

impl FileManager {
    /// `Foundation.FileManager.init(authorization:)`.
    #[cfg_attr(
        rydshift,
        rydshift_tool::apple(init = "init(authorization:)", module = "AppKit")
    )]
    pub fn with_authorization(
        platform: Platform,
        authorization: &NsWorkspaceAuthorization,
    ) -> FileManager {
        let _ = authorization;
        platform.never()
    }
}

impl FileWrapper {
    /// `Foundation.FileWrapper.icon`.
    #[cfg_attr(rydshift, rydshift_tool::apple(property = "icon", module = "AppKit"))]
    pub fn icon(&self) -> Option<NsImage> {
        match self.absent {}
    }

    /// Sets `Foundation.FileWrapper.icon`.
    #[cfg_attr(
        rydshift,
        rydshift_tool::apple(property = "icon", set, module = "AppKit")
    )]
    pub fn set_icon(&self, value: Option<&NsImage>) {
        let _ = value;
        match self.absent {}
    }
}

impl NsAffineTransform {
    /// `Foundation.NSAffineTransform.transform(_:)`.
    #[cfg_attr(
        rydshift,
        rydshift_tool::apple(method = "transform(_:)", module = "AppKit")
    )]
    pub fn transform_ns_bezier_path(&self, path: &NsBezierPath) -> NsBezierPath {
        let _ = path;
        match self.absent {}
    }

    /// `Foundation.NSAffineTransform.set()`.
    #[cfg_attr(rydshift, rydshift_tool::apple(method = "set()", module = "AppKit"))]
    pub fn set(&self) {
        match self.absent {}
    }

    /// `Foundation.NSAffineTransform.concat()`.
    #[cfg_attr(rydshift, rydshift_tool::apple(method = "concat()", module = "AppKit"))]
    pub fn concat(&self) {
        match self.absent {}
    }
}

impl NsAppleScript {
    /// `Foundation.NSAppleScript.richTextSource`.
    #[cfg_attr(
        rydshift,
        rydshift_tool::apple(property = "richTextSource", module = "AppKit")
    )]
    pub fn rich_text_source(&self) -> Option<NsAttributedString> {
        match self.absent {}
    }
}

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
    /// `AppKit.NSPasteboardReading.init(pasteboardPropertyList:ofType:)`.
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
}
