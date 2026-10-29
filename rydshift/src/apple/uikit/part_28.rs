// UIKit, the interface of iOS and Mac Catalyst.
//
// Written by `tooling/apple/` from the symbol graphs of Xcode build 17F42's SDKs:
// `pixi run generate:apple` writes it again; never edit it.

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

    /// `UIKit.NSTextAttachment.viewProvider(for:location:textContainer:)`.
    #[cfg_attr(
        rydshift,
        rydshift_tool::apple(method = "viewProvider(for:location:textContainer:)")
    )]
    pub fn view_provider(
        &self,
        parent_view: Option<&UiView>,
        location: &AnyNsTextLocation,
        text_container: Option<&NsTextContainer>,
    ) -> Option<NsTextAttachmentViewProvider> {
        let _ = (parent_view, location, text_container);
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

/// `any UIKit.NSTextAttachmentContainer`.
#[cfg_attr(
    rydshift,
    rydshift_tool::apple(protocol = "UIKit.NSTextAttachmentContainer")
)]
pub struct AnyNsTextAttachmentContainer {
    pub(crate) absent: Absent,
}

impl Clone for AnyNsTextAttachmentContainer {
    #[cfg_attr(rydshift, rydshift_tool::apple(identity))]
    fn clone(&self) -> Self {
        match self.absent {}
    }
}

impl AnyNsTextAttachmentContainer {
    /// Whether `other` is the same object.
    #[cfg_attr(rydshift, rydshift_tool::apple(identical))]
    pub fn identical(&self, other: &AnyNsTextAttachmentContainer) -> bool {
        let _ = other;
        match self.absent {}
    }
}

/// `any UIKit.NSTextAttachmentLayout`.
#[cfg_attr(
    rydshift,
    rydshift_tool::apple(protocol = "UIKit.NSTextAttachmentLayout")
)]
pub struct AnyNsTextAttachmentLayout {
    pub(crate) absent: Absent,
}

impl Clone for AnyNsTextAttachmentLayout {
    #[cfg_attr(rydshift, rydshift_tool::apple(identity))]
    fn clone(&self) -> Self {
        match self.absent {}
    }
}

impl AnyNsTextAttachmentLayout {
    /// Whether `other` is the same object.
    #[cfg_attr(rydshift, rydshift_tool::apple(identical))]
    pub fn identical(&self, other: &AnyNsTextAttachmentLayout) -> bool {
        let _ = other;
        match self.absent {}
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
