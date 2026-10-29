// AppKit, the Mac's interface.
//
// Written by `tooling/apple/` from the symbol graphs of Xcode build 17F42's SDKs:
// `pixi run generate:apple` writes it again; never edit it.

impl NsTextAttachmentCell {
    /// `AppKit.NSTextAttachmentCell.draw(withFrame:in:characterIndex:layoutManager:)`.
    #[cfg_attr(
        rydshift,
        rydshift_tool::apple(method = "draw(withFrame:in:characterIndex:layoutManager:)")
    )]
    pub fn draw_with_frame_in_character_index_layout_manager(
        &self,
        cell_frame: CgRect,
        control_view: Option<&NsView>,
        char_index: isize,
        layout_manager: &NsLayoutManager,
    ) {
        let _ = (cell_frame, control_view, char_index, layout_manager);
        match self.absent {}
    }

    /// `AppKit.NSTextAttachmentCell.wantsToTrackMouse(for:in:of:atCharacterIndex:)`.
    #[cfg_attr(
        rydshift,
        rydshift_tool::apple(method = "wantsToTrackMouse(for:in:of:atCharacterIndex:)")
    )]
    pub fn wants_to_track_mouse_for_in_of_at_character_index(
        &self,
        the_event: &NsEvent,
        cell_frame: CgRect,
        control_view: Option<&NsView>,
        char_index: isize,
    ) -> bool {
        let _ = (the_event, cell_frame, control_view, char_index);
        match self.absent {}
    }

    /// `AppKit.NSTextAttachmentCell.trackMouse(with:in:of:atCharacterIndex:untilMouseUp:)`.
    #[cfg_attr(
        rydshift,
        rydshift_tool::apple(method = "trackMouse(with:in:of:atCharacterIndex:untilMouseUp:)")
    )]
    pub fn track_mouse(
        &self,
        the_event: &NsEvent,
        cell_frame: CgRect,
        control_view: Option<&NsView>,
        char_index: isize,
        flag: bool,
    ) -> bool {
        let _ = (the_event, cell_frame, control_view, char_index, flag);
        match self.absent {}
    }

    /// `AppKit.NSTextAttachmentCell.cellFrame(for:proposedLineFragment:glyphPosition:characterIndex:)`.
    #[cfg_attr(
        rydshift,
        rydshift_tool::apple(
            method = "cellFrame(for:proposedLineFragment:glyphPosition:characterIndex:)",
            nonisolated
        )
    )]
    pub fn cell_frame(
        &self,
        text_container: &NsTextContainer,
        line_frag: CgRect,
        position: CgPoint,
        char_index: isize,
    ) -> CgRect {
        let _ = (text_container, line_frag, position, char_index);
        match self.absent {}
    }
}

/// `any AppKit.NSTextAttachmentCellProtocol`.
#[cfg_attr(
    rydshift,
    rydshift_tool::apple(protocol = "AppKit.NSTextAttachmentCellProtocol")
)]
pub struct AnyNsTextAttachmentCellProtocol {
    pub(crate) absent: Absent,
}

impl Clone for AnyNsTextAttachmentCellProtocol {
    #[cfg_attr(rydshift, rydshift_tool::apple(identity))]
    fn clone(&self) -> Self {
        match self.absent {}
    }
}

impl AnyNsTextAttachmentCellProtocol {
    /// Whether `other` is the same object.
    #[cfg_attr(rydshift, rydshift_tool::apple(identical))]
    pub fn identical(&self, other: &AnyNsTextAttachmentCellProtocol) -> bool {
        let _ = other;
        match self.absent {}
    }
}

/// `any AppKit.NSTextAttachmentContainer`.
#[cfg_attr(
    rydshift,
    rydshift_tool::apple(protocol = "AppKit.NSTextAttachmentContainer")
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

/// `any AppKit.NSTextAttachmentLayout`.
#[cfg_attr(
    rydshift,
    rydshift_tool::apple(protocol = "AppKit.NSTextAttachmentLayout")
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

/// `AppKit.NSTextAttachmentViewProvider`.
#[cfg_attr(
    rydshift,
    rydshift_tool::apple(class = "AppKit.NSTextAttachmentViewProvider")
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

    /// The value, where `object` is a `AppKit.NSTextAttachmentViewProvider`.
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
