// AppKit, the Mac's interface.
//
// Written by `tooling/apple/` from the symbol graphs of Xcode build 17F42's SDKs:
// `pixi run generate:apple` writes it again; never edit it.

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
    #[cfg_attr(rydshift, rydshift_tool::apple(method = "cellSize()"))]
    pub fn cell_size(&self) -> CgSize {
        match self.absent {}
    }

    /// `AppKit.NSTextAttachmentCell.cellBaselineOffset()`.
    #[cfg_attr(rydshift, rydshift_tool::apple(method = "cellBaselineOffset()"))]
    pub fn cell_baseline_offset(&self) -> CgPoint {
        match self.absent {}
    }

    /// `AppKit.NSTextAttachmentCell.attachment`.
    #[cfg_attr(rydshift, rydshift_tool::apple(property = "attachment"))]
    pub fn attachment(&self) -> Option<NsTextAttachment> {
        match self.absent {}
    }

    /// Sets `AppKit.NSTextAttachmentCell.attachment`.
    #[cfg_attr(rydshift, rydshift_tool::apple(property = "attachment", set))]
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
            method = "cellFrame(for:proposedLineFragment:glyphPosition:characterIndex:)"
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

impl NsTextAttachmentViewProvider {
    /// `AppKit.NSTextAttachmentViewProvider.textAttachment`.
    #[cfg_attr(rydshift, rydshift_tool::apple(property = "textAttachment"))]
    pub fn text_attachment(&self) -> Option<NsTextAttachment> {
        match self.absent {}
    }

    /// `AppKit.NSTextAttachmentViewProvider.textLayoutManager`.
    #[cfg_attr(rydshift, rydshift_tool::apple(property = "textLayoutManager"))]
    pub fn text_layout_manager(&self) -> Option<NsTextLayoutManager> {
        match self.absent {}
    }

    /// `AppKit.NSTextAttachmentViewProvider.view`.
    #[cfg_attr(rydshift, rydshift_tool::apple(property = "view"))]
    pub fn view(&self) -> Option<NsView> {
        match self.absent {}
    }

    /// Sets `AppKit.NSTextAttachmentViewProvider.view`.
    #[cfg_attr(rydshift, rydshift_tool::apple(property = "view", set))]
    pub fn set_view(&self, value: Option<&NsView>) {
        let _ = value;
        match self.absent {}
    }

    /// `AppKit.NSTextAttachmentViewProvider.loadView()`.
    #[cfg_attr(rydshift, rydshift_tool::apple(method = "loadView()"))]
    pub fn load_view(&self) {
        match self.absent {}
    }

    /// `AppKit.NSTextAttachmentViewProvider.tracksTextAttachmentViewBounds`.
    #[cfg_attr(
        rydshift,
        rydshift_tool::apple(property = "tracksTextAttachmentViewBounds")
    )]
    pub fn tracks_text_attachment_view_bounds(&self) -> bool {
        match self.absent {}
    }

    /// Sets `AppKit.NSTextAttachmentViewProvider.tracksTextAttachmentViewBounds`.
    #[cfg_attr(
        rydshift,
        rydshift_tool::apple(property = "tracksTextAttachmentViewBounds", set)
    )]
    pub fn set_tracks_text_attachment_view_bounds(&self, value: bool) {
        let _ = value;
        match self.absent {}
    }
}
