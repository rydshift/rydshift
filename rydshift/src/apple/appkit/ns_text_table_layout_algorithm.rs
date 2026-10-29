// AppKit, the Mac's interface.
//
// Written by `tooling/apple/` from the symbol graphs of Xcode build 17F42's SDKs:
// `pixi run generate:apple` writes it again; never edit it.

/// `AppKit.NSTextTable.LayoutAlgorithm`.
#[cfg_attr(
    rydshift,
    rydshift_tool::apple(raw = "AppKit.NSTextTable.LayoutAlgorithm")
)]
#[derive(Clone, Copy, PartialEq, Eq, Hash, Debug)]
pub struct NsTextTableLayoutAlgorithm(pub usize);

impl NsTextTableLayoutAlgorithm {
    /// `AppKit.NSTextTable.LayoutAlgorithm.automaticLayoutAlgorithm`.
    pub const AUTOMATIC_LAYOUT_ALGORITHM: NsTextTableLayoutAlgorithm =
        NsTextTableLayoutAlgorithm(0);

    /// `AppKit.NSTextTable.LayoutAlgorithm.fixedLayoutAlgorithm`.
    pub const FIXED_LAYOUT_ALGORITHM: NsTextTableLayoutAlgorithm = NsTextTableLayoutAlgorithm(1);
}

/// `AppKit.NSTextView`.
#[cfg_attr(
    rydshift,
    rydshift_tool::apple(class = "AppKit.NSTextView", main_actor)
)]
pub struct NsTextView {
    pub(crate) absent: Absent,
    /// Keeps the value on the main thread, which made it.
    local: PhantomData<*const ()>,
}

impl Clone for NsTextView {
    #[cfg_attr(rydshift, rydshift_tool::apple(identity))]
    fn clone(&self) -> Self {
        let _ = self.local;
        match self.absent {}
    }
}

impl NsTextView {
    /// The value as a `AppKit.NSText`, a class it descends from.
    #[cfg_attr(rydshift, rydshift_tool::apple(upcast))]
    pub fn as_ns_text(&self) -> NsText {
        match self.absent {}
    }

    /// The value as a `AppKit.NSView`, a class it descends from.
    #[cfg_attr(rydshift, rydshift_tool::apple(upcast))]
    pub fn as_ns_view(&self) -> NsView {
        match self.absent {}
    }

    /// The value as a `AppKit.NSResponder`, a class it descends from.
    #[cfg_attr(rydshift, rydshift_tool::apple(upcast))]
    pub fn as_ns_responder(&self) -> NsResponder {
        match self.absent {}
    }

    /// The value as a `ObjectiveC.NSObject`, a class it descends from.
    #[cfg_attr(rydshift, rydshift_tool::apple(upcast))]
    pub fn as_ns_object(&self) -> NsObject {
        match self.absent {}
    }

    /// The value, where `object` is a `AppKit.NSTextView`.
    #[cfg_attr(rydshift, rydshift_tool::apple(downcast))]
    pub fn downcast(object: &NsObject) -> Option<NsTextView> {
        let _ = object;
        None
    }

    /// Whether `other` is the same object.
    #[cfg_attr(rydshift, rydshift_tool::apple(identical))]
    pub fn identical(&self, other: &NsTextView) -> bool {
        let _ = other;
        match self.absent {}
    }
}

impl NsTextView {
    /// `AppKit.NSTextView.init(frame:textContainer:)`.
    #[cfg_attr(rydshift, rydshift_tool::apple(init = "init(frame:textContainer:)"))]
    pub fn with_frame_text_container(
        main: MainThread,
        frame_rect: CgRect,
        container: Option<&NsTextContainer>,
    ) -> NsTextView {
        let _ = (frame_rect, container);
        main.never()
    }

    /// `AppKit.NSTextView.init(coder:)`.
    #[cfg_attr(rydshift, rydshift_tool::apple(init = "init(coder:)"))]
    pub fn with_coder(main: MainThread, coder: &NsCoder) -> Option<NsTextView> {
        let _ = coder;
        main.never()
    }

    /// `AppKit.NSTextView.init(frame:)`.
    #[cfg_attr(rydshift, rydshift_tool::apple(init = "init(frame:)"))]
    pub fn with_frame(main: MainThread, frame_rect: CgRect) -> NsTextView {
        let _ = frame_rect;
        main.never()
    }

    /// `AppKit.NSTextView.init(usingTextLayoutManager:)`.
    #[cfg_attr(rydshift, rydshift_tool::apple(init = "init(usingTextLayoutManager:)"))]
    pub fn with_using_text_layout_manager(
        main: MainThread,
        using_text_layout_manager: bool,
    ) -> NsTextView {
        let _ = using_text_layout_manager;
        main.never()
    }

    /// `AppKit.NSTextView.textContainer`.
    #[cfg_attr(rydshift, rydshift_tool::apple(property = "textContainer"))]
    pub fn text_container(&self) -> Option<NsTextContainer> {
        match self.absent {}
    }

    /// Sets `AppKit.NSTextView.textContainer`.
    #[cfg_attr(rydshift, rydshift_tool::apple(property = "textContainer", set))]
    pub fn set_text_container(&self, value: Option<&NsTextContainer>) {
        let _ = value;
        match self.absent {}
    }

    /// `AppKit.NSTextView.replaceTextContainer(_:)`.
    #[cfg_attr(rydshift, rydshift_tool::apple(method = "replaceTextContainer(_:)"))]
    pub fn replace_text_container(&self, new_container: &NsTextContainer) {
        let _ = new_container;
        match self.absent {}
    }

    /// `AppKit.NSTextView.textContainerInset`.
    #[cfg_attr(rydshift, rydshift_tool::apple(property = "textContainerInset"))]
    pub fn text_container_inset(&self) -> CgSize {
        match self.absent {}
    }

    /// Sets `AppKit.NSTextView.textContainerInset`.
    #[cfg_attr(rydshift, rydshift_tool::apple(property = "textContainerInset", set))]
    pub fn set_text_container_inset(&self, value: CgSize) {
        let _ = value;
        match self.absent {}
    }

    /// `AppKit.NSTextView.textContainerOrigin`.
    #[cfg_attr(rydshift, rydshift_tool::apple(property = "textContainerOrigin"))]
    pub fn text_container_origin(&self) -> CgPoint {
        match self.absent {}
    }
}

impl NsTextView {
    /// `AppKit.NSTextView.invalidateTextContainerOrigin()`.
    #[cfg_attr(
        rydshift,
        rydshift_tool::apple(method = "invalidateTextContainerOrigin()")
    )]
    pub fn invalidate_text_container_origin(&self) {
        match self.absent {}
    }

    /// `AppKit.NSTextView.layoutManager`.
    #[cfg_attr(rydshift, rydshift_tool::apple(property = "layoutManager"))]
    pub fn layout_manager(&self) -> Option<NsLayoutManager> {
        match self.absent {}
    }

    /// `AppKit.NSTextView.textStorage`.
    #[cfg_attr(rydshift, rydshift_tool::apple(property = "textStorage"))]
    pub fn text_storage(&self) -> Option<NsTextStorage> {
        match self.absent {}
    }

    /// `AppKit.NSTextView.textLayoutManager`.
    #[cfg_attr(rydshift, rydshift_tool::apple(property = "textLayoutManager"))]
    pub fn text_layout_manager(&self) -> Option<NsTextLayoutManager> {
        match self.absent {}
    }

    /// `AppKit.NSTextView.textContentStorage`.
    #[cfg_attr(rydshift, rydshift_tool::apple(property = "textContentStorage"))]
    pub fn text_content_storage(&self) -> Option<NsTextContentStorage> {
        match self.absent {}
    }

    /// `AppKit.NSTextView.setConstrainedFrameSize(_:)`.
    #[cfg_attr(rydshift, rydshift_tool::apple(method = "setConstrainedFrameSize(_:)"))]
    pub fn set_constrained_frame_size(&self, desired_size: CgSize) {
        let _ = desired_size;
        match self.absent {}
    }

    /// `AppKit.NSTextView.setAlignment(_:range:)`.
    #[cfg_attr(rydshift, rydshift_tool::apple(method = "setAlignment(_:range:)"))]
    pub fn set_alignment(&self, alignment: NsTextAlignment, range: NsRange) {
        let _ = (alignment, range);
        match self.absent {}
    }

    /// `AppKit.NSTextView.setBaseWritingDirection(_:range:)`.
    #[cfg_attr(
        rydshift,
        rydshift_tool::apple(method = "setBaseWritingDirection(_:range:)")
    )]
    pub fn set_base_writing_direction(
        &self,
        writing_direction: NsWritingDirection,
        range: NsRange,
    ) {
        let _ = (writing_direction, range);
        match self.absent {}
    }

    /// `AppKit.NSTextView.turnOffKerning(_:)`.
    #[cfg_attr(rydshift, rydshift_tool::apple(method = "turnOffKerning(_:)"))]
    pub fn turn_off_kerning(&self, sender: Option<&NsObject>) {
        let _ = sender;
        match self.absent {}
    }

    /// `AppKit.NSTextView.tightenKerning(_:)`.
    #[cfg_attr(rydshift, rydshift_tool::apple(method = "tightenKerning(_:)"))]
    pub fn tighten_kerning(&self, sender: Option<&NsObject>) {
        let _ = sender;
        match self.absent {}
    }
}
