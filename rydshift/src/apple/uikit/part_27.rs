// UIKit, the interface of iOS and Mac Catalyst.
//
// Written by `tooling/apple/` from the symbol graphs of Xcode build 17F42's SDKs:
// `pixi run generate:apple` writes it again; never edit it.

impl NsTextAttachment {
    /// `UIKit.NSTextAttachment.init(data:ofType:)`.
    #[cfg_attr(rydshift, rydshift_tool::apple(init = "init(data:ofType:)"))]
    pub fn with_data_of_type(
        platform: Platform,
        content_data: Option<&[u8]>,
        uti: Option<&str>,
    ) -> NsTextAttachment {
        let _ = (content_data, uti);
        platform.never()
    }

    /// `UIKit.NSTextAttachment.contents`.
    #[cfg_attr(rydshift, rydshift_tool::apple(property = "contents"))]
    pub fn contents(&self) -> Option<Vec<u8>> {
        match self.absent {}
    }

    /// Sets `UIKit.NSTextAttachment.contents`.
    #[cfg_attr(rydshift, rydshift_tool::apple(property = "contents", set))]
    pub fn set_contents(&self, value: Option<&[u8]>) {
        let _ = value;
        match self.absent {}
    }

    /// `UIKit.NSTextAttachment.fileType`.
    #[cfg_attr(rydshift, rydshift_tool::apple(property = "fileType"))]
    pub fn file_type(&self) -> Option<String> {
        match self.absent {}
    }

    /// Sets `UIKit.NSTextAttachment.fileType`.
    #[cfg_attr(rydshift, rydshift_tool::apple(property = "fileType", set))]
    pub fn set_file_type(&self, value: Option<&str>) {
        let _ = value;
        match self.absent {}
    }

    /// `UIKit.NSTextAttachment.image`.
    #[cfg_attr(rydshift, rydshift_tool::apple(property = "image"))]
    pub fn image(&self) -> Option<UiImage> {
        match self.absent {}
    }

    /// Sets `UIKit.NSTextAttachment.image`.
    #[cfg_attr(rydshift, rydshift_tool::apple(property = "image", set))]
    pub fn set_image(&self, value: Option<&UiImage>) {
        let _ = value;
        match self.absent {}
    }

    /// `UIKit.NSTextAttachment.bounds`.
    #[cfg_attr(rydshift, rydshift_tool::apple(property = "bounds"))]
    pub fn bounds(&self) -> CgRect {
        match self.absent {}
    }

    /// Sets `UIKit.NSTextAttachment.bounds`.
    #[cfg_attr(rydshift, rydshift_tool::apple(property = "bounds", set))]
    pub fn set_bounds(&self, value: CgRect) {
        let _ = value;
        match self.absent {}
    }

    /// `UIKit.NSTextAttachment.fileWrapper`.
    #[cfg_attr(rydshift, rydshift_tool::apple(property = "fileWrapper"))]
    pub fn file_wrapper(&self) -> Option<FileWrapper> {
        match self.absent {}
    }
}

impl NsTextAttachment {
    /// Sets `UIKit.NSTextAttachment.fileWrapper`.
    #[cfg_attr(rydshift, rydshift_tool::apple(property = "fileWrapper", set))]
    pub fn set_file_wrapper(&self, value: Option<&FileWrapper>) {
        let _ = value;
        match self.absent {}
    }

    /// `UIKit.NSTextAttachment.lineLayoutPadding`.
    #[cfg_attr(rydshift, rydshift_tool::apple(property = "lineLayoutPadding"))]
    pub fn line_layout_padding(&self) -> f64 {
        match self.absent {}
    }

    /// Sets `UIKit.NSTextAttachment.lineLayoutPadding`.
    #[cfg_attr(rydshift, rydshift_tool::apple(property = "lineLayoutPadding", set))]
    pub fn set_line_layout_padding(&self, value: f64) {
        let _ = value;
        match self.absent {}
    }

    /// `UIKit.NSTextAttachment.allowsTextAttachmentView`.
    #[cfg_attr(rydshift, rydshift_tool::apple(property = "allowsTextAttachmentView"))]
    pub fn allows_text_attachment_view(&self) -> bool {
        match self.absent {}
    }

    /// Sets `UIKit.NSTextAttachment.allowsTextAttachmentView`.
    #[cfg_attr(
        rydshift,
        rydshift_tool::apple(property = "allowsTextAttachmentView", set)
    )]
    pub fn set_allows_text_attachment_view(&self, value: bool) {
        let _ = value;
        match self.absent {}
    }

    /// `UIKit.NSTextAttachment.usesTextAttachmentView`.
    #[cfg_attr(rydshift, rydshift_tool::apple(property = "usesTextAttachmentView"))]
    pub fn uses_text_attachment_view(&self) -> bool {
        match self.absent {}
    }

    /// `UIKit.NSTextAttachment.init(coder:)`.
    #[cfg_attr(rydshift, rydshift_tool::apple(init = "init(coder:)"))]
    pub fn with_coder(platform: Platform, coder: &NsCoder) -> Option<NsTextAttachment> {
        let _ = coder;
        platform.never()
    }

    /// `UIKit.NSTextAttachment.character`.
    #[cfg_attr(rydshift, rydshift_tool::apple(static_property = "character"))]
    pub fn character(platform: Platform) -> isize {
        platform.never()
    }

    /// `UIKit.NSTextAttachment.init(image:)`.
    #[cfg_attr(rydshift, rydshift_tool::apple(init = "init(image:)"))]
    pub fn with_image(platform: Platform, image: &UiImage) -> NsTextAttachment {
        let _ = image;
        platform.never()
    }

    /// `UIKit.NSTextAttachment.init()`.
    #[cfg_attr(rydshift, rydshift_tool::apple(init = "init()"))]
    pub fn new(platform: Platform) -> NsTextAttachment {
        platform.never()
    }
}
