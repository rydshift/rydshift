// AppKit, the Mac's interface.
//
// Written by `tooling/apple/` from the symbol graphs of Xcode build 17F42's SDKs:
// `pixi run generate:apple` writes it again; never edit it.

/// `AppKit.NSTextAttachment`.
#[cfg_attr(rydshift, rydshift_tool::apple(class = "AppKit.NSTextAttachment"))]
pub struct NsTextAttachment {
    pub(crate) absent: Absent,
}

impl Clone for NsTextAttachment {
    #[cfg_attr(rydshift, rydshift_tool::apple(identity))]
    fn clone(&self) -> Self {
        match self.absent {}
    }
}

impl NsTextAttachment {
    /// The value as a `ObjectiveC.NSObject`, a class it descends from.
    #[cfg_attr(rydshift, rydshift_tool::apple(upcast))]
    pub fn as_ns_object(&self) -> NsObject {
        match self.absent {}
    }

    /// The value, where `object` is a `AppKit.NSTextAttachment`.
    #[cfg_attr(rydshift, rydshift_tool::apple(downcast))]
    pub fn downcast(object: &NsObject) -> Option<NsTextAttachment> {
        let _ = object;
        None
    }

    /// Whether `other` is the same object.
    #[cfg_attr(rydshift, rydshift_tool::apple(identical))]
    pub fn identical(&self, other: &NsTextAttachment) -> bool {
        let _ = other;
        match self.absent {}
    }
}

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
