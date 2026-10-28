// UIKit, the interface of iOS and Mac Catalyst.
//
// Written by `tooling/apple/` from the symbol graphs of Xcode build 17F42's SDKs:
// `pixi run generate:apple` writes it again; never edit it.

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

impl NsTextAttachment {
    /// `UIKit.NSTextAttachment.image(forBounds:textContainer:characterIndex:)`.
    #[cfg_attr(
        rydshift,
        rydshift_tool::apple(method = "image(forBounds:textContainer:characterIndex:)")
    )]
    pub fn image_for_bounds_text_container_character_index(
        &self,
        image_bounds: CgRect,
        text_container: Option<&NsTextContainer>,
        char_index: isize,
    ) -> Option<UiImage> {
        let _ = (image_bounds, text_container, char_index);
        match self.absent {}
    }

    /// `UIKit.NSTextAttachment.attachmentBounds(for:proposedLineFragment:glyphPosition:characterIndex:)`.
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

    /// `UIKit.NSTextAttachment.adjustsImageSizeForAccessibilityContentSizeCategory`.
    #[cfg_attr(
        rydshift,
        rydshift_tool::apple(
            property = "adjustsImageSizeForAccessibilityContentSizeCategory",
            main_actor
        )
    )]
    pub fn adjusts_image_size_for_accessibility_content_size_category(
        &self,
        main: MainThread,
    ) -> bool {
        main.never()
    }

    /// Sets `UIKit.NSTextAttachment.adjustsImageSizeForAccessibilityContentSizeCategory`.
    #[cfg_attr(
        rydshift,
        rydshift_tool::apple(
            property = "adjustsImageSizeForAccessibilityContentSizeCategory",
            set,
            main_actor
        )
    )]
    pub fn set_adjusts_image_size_for_accessibility_content_size_category(
        &self,
        main: MainThread,
        value: bool,
    ) {
        let _ = value;
        main.never()
    }

    /// `UIKit.NSTextAttachment.encode(with:)`.
    #[cfg_attr(rydshift, rydshift_tool::apple(method = "encode(with:)"))]
    pub fn encode(&self, coder: &NsCoder) {
        let _ = coder;
        match self.absent {}
    }

    /// `UIKit.NSTextAttachment.supportsSecureCoding`.
    #[cfg_attr(
        rydshift,
        rydshift_tool::apple(static_property = "supportsSecureCoding")
    )]
    pub fn supports_secure_coding(platform: Platform) -> bool {
        platform.never()
    }
}

/// `UIKit.NSTextAttachmentViewProvider`.
#[cfg_attr(
    rydshift,
    rydshift_tool::apple(class = "UIKit.NSTextAttachmentViewProvider")
)]
pub struct NsTextAttachmentViewProvider {
    pub(crate) absent: Absent,
}

impl Clone for NsTextAttachmentViewProvider {
    #[cfg_attr(rydshift, rydshift_tool::apple(identity))]
    fn clone(&self) -> Self {
        match self.absent {}
    }
}

impl NsTextAttachmentViewProvider {
    /// The value as a `ObjectiveC.NSObject`, a class it descends from.
    #[cfg_attr(rydshift, rydshift_tool::apple(upcast))]
    pub fn as_ns_object(&self) -> NsObject {
        match self.absent {}
    }

    /// The value, where `object` is a `UIKit.NSTextAttachmentViewProvider`.
    #[cfg_attr(rydshift, rydshift_tool::apple(downcast))]
    pub fn downcast(object: &NsObject) -> Option<NsTextAttachmentViewProvider> {
        let _ = object;
        None
    }

    /// Whether `other` is the same object.
    #[cfg_attr(rydshift, rydshift_tool::apple(identical))]
    pub fn identical(&self, other: &NsTextAttachmentViewProvider) -> bool {
        let _ = other;
        match self.absent {}
    }
}
