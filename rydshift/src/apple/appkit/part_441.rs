// AppKit, the Mac's interface.
//
// Written by `tooling/apple/` from the symbol graphs of Xcode build 17F42's SDKs:
// `pixi run generate:apple` writes it again; never edit it.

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

/// `AppKit.NSTextAttachmentCell`.
#[cfg_attr(
    rydshift,
    rydshift_tool::apple(class = "AppKit.NSTextAttachmentCell", main_actor)
)]
pub struct NsTextAttachmentCell {
    pub(crate) absent: Absent,
    /// Keeps the value on the main thread, which made it.
    local: PhantomData<*const ()>,
}

impl Clone for NsTextAttachmentCell {
    #[cfg_attr(rydshift, rydshift_tool::apple(identity))]
    fn clone(&self) -> Self {
        let _ = self.local;
        match self.absent {}
    }
}

impl NsTextAttachmentCell {
    /// The value as a `AppKit.NSCell`, a class it descends from.
    #[cfg_attr(rydshift, rydshift_tool::apple(upcast))]
    pub fn as_ns_cell(&self) -> NsCell {
        match self.absent {}
    }

    /// The value as a `ObjectiveC.NSObject`, a class it descends from.
    #[cfg_attr(rydshift, rydshift_tool::apple(upcast))]
    pub fn as_ns_object(&self) -> NsObject {
        match self.absent {}
    }

    /// The value, where `object` is a `AppKit.NSTextAttachmentCell`.
    #[cfg_attr(rydshift, rydshift_tool::apple(downcast))]
    pub fn downcast(object: &NsObject) -> Option<NsTextAttachmentCell> {
        let _ = object;
        None
    }

    /// Whether `other` is the same object.
    #[cfg_attr(rydshift, rydshift_tool::apple(identical))]
    pub fn identical(&self, other: &NsTextAttachmentCell) -> bool {
        let _ = other;
        match self.absent {}
    }
}

impl NsTextAttachmentCell {
    /// `AppKit.NSTextAttachmentCell.init()`.
    #[cfg_attr(rydshift, rydshift_tool::apple(init = "init()"))]
    pub fn new(main: MainThread) -> NsTextAttachmentCell {
        main.never()
    }

    /// `AppKit.NSTextAttachmentCell.init(textCell:)`.
    #[cfg_attr(rydshift, rydshift_tool::apple(init = "init(textCell:)"))]
    pub fn with_text_cell(main: MainThread, string: &str) -> NsTextAttachmentCell {
        let _ = string;
        main.never()
    }

    /// `AppKit.NSTextAttachmentCell.init(imageCell:)`.
    #[cfg_attr(rydshift, rydshift_tool::apple(init = "init(imageCell:)"))]
    pub fn with_image_cell(main: MainThread, image: Option<&NsImage>) -> NsTextAttachmentCell {
        let _ = image;
        main.never()
    }

    /// `AppKit.NSTextAttachmentCell.init(coder:)`.
    #[cfg_attr(rydshift, rydshift_tool::apple(init = "init(coder:)"))]
    pub fn with_coder(main: MainThread, coder: &NsCoder) -> NsTextAttachmentCell {
        let _ = coder;
        main.never()
    }

    /// `AppKit.NSTextAttachmentCell.wantsToTrackMouse()`.
    #[cfg_attr(rydshift, rydshift_tool::apple(method = "wantsToTrackMouse()"))]
    pub fn wants_to_track_mouse(&self) -> bool {
        match self.absent {}
    }

    /// `AppKit.NSTextAttachmentCell.cellSize()`.
    #[cfg_attr(rydshift, rydshift_tool::apple(method = "cellSize()", nonisolated))]
    pub fn cell_size(&self) -> CgSize {
        match self.absent {}
    }

    /// `AppKit.NSTextAttachmentCell.cellBaselineOffset()`.
    #[cfg_attr(
        rydshift,
        rydshift_tool::apple(method = "cellBaselineOffset()", nonisolated)
    )]
    pub fn cell_baseline_offset(&self) -> CgPoint {
        match self.absent {}
    }

    /// `AppKit.NSTextAttachmentCell.attachment`.
    #[cfg_attr(rydshift, rydshift_tool::apple(property = "attachment", nonisolated))]
    pub fn attachment(&self) -> Option<NsTextAttachment> {
        match self.absent {}
    }

    /// Sets `AppKit.NSTextAttachmentCell.attachment`.
    #[cfg_attr(
        rydshift,
        rydshift_tool::apple(property = "attachment", set, nonisolated)
    )]
    pub fn set_attachment(&self, value: Option<&NsTextAttachment>) {
        let _ = value;
        match self.absent {}
    }

    /// `AppKit.NSTextAttachmentCell.draw(withFrame:in:characterIndex:)`.
    #[cfg_attr(
        rydshift,
        rydshift_tool::apple(method = "draw(withFrame:in:characterIndex:)")
    )]
    pub fn draw_with_frame_in_character_index(
        &self,
        cell_frame: CgRect,
        control_view: Option<&NsView>,
        char_index: isize,
    ) {
        let _ = (cell_frame, control_view, char_index);
        match self.absent {}
    }
}
