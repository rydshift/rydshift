// AppKit, the Mac's interface.
//
// Written by `tooling/apple/` from the symbol graphs of Xcode build 17F42's SDKs:
// `pixi run generate:apple` writes it again; never edit it.

impl NsTextAttachment {
    /// `AppKit.NSTextAttachment.init(data:ofType:)`.
    #[cfg_attr(rydshift, rydshift_tool::apple(init = "init(data:ofType:)"))]
    pub fn with_data_of_type(
        platform: Platform,
        content_data: Option<&[u8]>,
        uti: Option<&str>,
    ) -> NsTextAttachment {
        let _ = (content_data, uti);
        platform.never()
    }

    /// `AppKit.NSTextAttachment.init(fileWrapper:)`.
    #[cfg_attr(rydshift, rydshift_tool::apple(init = "init(fileWrapper:)"))]
    pub fn with_file_wrapper(
        platform: Platform,
        file_wrapper: Option<&FileWrapper>,
    ) -> NsTextAttachment {
        let _ = file_wrapper;
        platform.never()
    }

    /// `AppKit.NSTextAttachment.contents`.
    #[cfg_attr(rydshift, rydshift_tool::apple(property = "contents"))]
    pub fn contents(&self) -> Option<Vec<u8>> {
        match self.absent {}
    }

    /// Sets `AppKit.NSTextAttachment.contents`.
    #[cfg_attr(rydshift, rydshift_tool::apple(property = "contents", set))]
    pub fn set_contents(&self, value: Option<&[u8]>) {
        let _ = value;
        match self.absent {}
    }

    /// `AppKit.NSTextAttachment.fileType`.
    #[cfg_attr(rydshift, rydshift_tool::apple(property = "fileType"))]
    pub fn file_type(&self) -> Option<String> {
        match self.absent {}
    }

    /// Sets `AppKit.NSTextAttachment.fileType`.
    #[cfg_attr(rydshift, rydshift_tool::apple(property = "fileType", set))]
    pub fn set_file_type(&self, value: Option<&str>) {
        let _ = value;
        match self.absent {}
    }

    /// `AppKit.NSTextAttachment.image`.
    #[cfg_attr(rydshift, rydshift_tool::apple(property = "image"))]
    pub fn image(&self) -> Option<NsImage> {
        match self.absent {}
    }

    /// Sets `AppKit.NSTextAttachment.image`.
    #[cfg_attr(rydshift, rydshift_tool::apple(property = "image", set))]
    pub fn set_image(&self, value: Option<&NsImage>) {
        let _ = value;
        match self.absent {}
    }

    /// `AppKit.NSTextAttachment.bounds`.
    #[cfg_attr(rydshift, rydshift_tool::apple(property = "bounds"))]
    pub fn bounds(&self) -> CgRect {
        match self.absent {}
    }

    /// Sets `AppKit.NSTextAttachment.bounds`.
    #[cfg_attr(rydshift, rydshift_tool::apple(property = "bounds", set))]
    pub fn set_bounds(&self, value: CgRect) {
        let _ = value;
        match self.absent {}
    }
}

impl NsTextAttachment {
    /// `AppKit.NSTextAttachment.fileWrapper`.
    #[cfg_attr(rydshift, rydshift_tool::apple(property = "fileWrapper"))]
    pub fn file_wrapper(&self) -> Option<FileWrapper> {
        match self.absent {}
    }

    /// Sets `AppKit.NSTextAttachment.fileWrapper`.
    #[cfg_attr(rydshift, rydshift_tool::apple(property = "fileWrapper", set))]
    pub fn set_file_wrapper(&self, value: Option<&FileWrapper>) {
        let _ = value;
        match self.absent {}
    }

    /// `AppKit.NSTextAttachment.attachmentCell`.
    #[cfg_attr(rydshift, rydshift_tool::apple(property = "attachmentCell"))]
    pub fn attachment_cell(&self) -> Option<AnyNsTextAttachmentCellProtocol> {
        match self.absent {}
    }

    /// Sets `AppKit.NSTextAttachment.attachmentCell`.
    #[cfg_attr(rydshift, rydshift_tool::apple(property = "attachmentCell", set))]
    pub fn set_attachment_cell(&self, value: Option<&AnyNsTextAttachmentCellProtocol>) {
        let _ = value;
        match self.absent {}
    }

    /// `AppKit.NSTextAttachment.lineLayoutPadding`.
    #[cfg_attr(rydshift, rydshift_tool::apple(property = "lineLayoutPadding"))]
    pub fn line_layout_padding(&self) -> f64 {
        match self.absent {}
    }

    /// Sets `AppKit.NSTextAttachment.lineLayoutPadding`.
    #[cfg_attr(rydshift, rydshift_tool::apple(property = "lineLayoutPadding", set))]
    pub fn set_line_layout_padding(&self, value: f64) {
        let _ = value;
        match self.absent {}
    }

    /// `AppKit.NSTextAttachment.allowsTextAttachmentView`.
    #[cfg_attr(rydshift, rydshift_tool::apple(property = "allowsTextAttachmentView"))]
    pub fn allows_text_attachment_view(&self) -> bool {
        match self.absent {}
    }

    /// Sets `AppKit.NSTextAttachment.allowsTextAttachmentView`.
    #[cfg_attr(
        rydshift,
        rydshift_tool::apple(property = "allowsTextAttachmentView", set)
    )]
    pub fn set_allows_text_attachment_view(&self, value: bool) {
        let _ = value;
        match self.absent {}
    }

    /// `AppKit.NSTextAttachment.usesTextAttachmentView`.
    #[cfg_attr(rydshift, rydshift_tool::apple(property = "usesTextAttachmentView"))]
    pub fn uses_text_attachment_view(&self) -> bool {
        match self.absent {}
    }

    /// `AppKit.NSTextAttachment.init(coder:)`.
    #[cfg_attr(rydshift, rydshift_tool::apple(init = "init(coder:)"))]
    pub fn with_coder(platform: Platform, coder: &NsCoder) -> Option<NsTextAttachment> {
        let _ = coder;
        platform.never()
    }
}

impl NsTextAttachment {
    /// `AppKit.NSTextAttachment.character`.
    #[cfg_attr(rydshift, rydshift_tool::apple(static_property = "character"))]
    pub fn character(platform: Platform) -> isize {
        platform.never()
    }

    /// `AppKit.NSTextAttachment.init()`.
    #[cfg_attr(rydshift, rydshift_tool::apple(init = "init()"))]
    pub fn new(platform: Platform) -> NsTextAttachment {
        platform.never()
    }

    /// `AppKit.NSTextAttachment.image(forBounds:textContainer:characterIndex:)`.
    #[cfg_attr(
        rydshift,
        rydshift_tool::apple(method = "image(forBounds:textContainer:characterIndex:)")
    )]
    pub fn image_for_bounds_text_container_character_index(
        &self,
        image_bounds: CgRect,
        text_container: Option<&NsTextContainer>,
        char_index: isize,
    ) -> Option<NsImage> {
        let _ = (image_bounds, text_container, char_index);
        match self.absent {}
    }

    /// `AppKit.NSTextAttachment.attachmentBounds(for:proposedLineFragment:glyphPosition:characterIndex:)`.
    #[cfg_attr(
        rydshift,
        rydshift_tool::apple(
            method = "attachmentBounds(for:proposedLineFragment:glyphPosition:characterIndex:)"
        )
    )]
    pub fn attachment_bounds(
        &self,
        text_container: Option<&NsTextContainer>,
        line_frag: CgRect,
        position: CgPoint,
        char_index: isize,
    ) -> CgRect {
        let _ = (text_container, line_frag, position, char_index);
        match self.absent {}
    }

    /// `AppKit.NSTextAttachment.viewProvider(for:location:textContainer:)`.
    #[cfg_attr(
        rydshift,
        rydshift_tool::apple(method = "viewProvider(for:location:textContainer:)")
    )]
    pub fn view_provider(
        &self,
        parent_view: Option<&NsView>,
        location: &AnyNsTextLocation,
        text_container: Option<&NsTextContainer>,
    ) -> Option<NsTextAttachmentViewProvider> {
        let _ = (parent_view, location, text_container);
        match self.absent {}
    }

    /// `AppKit.NSTextAttachment.encode(with:)`.
    #[cfg_attr(rydshift, rydshift_tool::apple(method = "encode(with:)"))]
    pub fn encode(&self, coder: &NsCoder) {
        let _ = coder;
        match self.absent {}
    }

    /// `AppKit.NSTextAttachment.supportsSecureCoding`.
    #[cfg_attr(
        rydshift,
        rydshift_tool::apple(static_property = "supportsSecureCoding")
    )]
    pub fn supports_secure_coding(platform: Platform) -> bool {
        platform.never()
    }
}
