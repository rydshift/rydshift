// AppKit, the Mac's interface.
//
// Written by `tooling/apple/` from the symbol graphs of Xcode build 17F42's SDKs:
// `pixi run generate:apple` writes it again; never edit it.

/// `AppKit.NSScrollView`.
#[cfg_attr(
    rydshift,
    rydshift_tool::apple(class = "AppKit.NSScrollView", main_actor)
)]
pub struct NsScrollView {
    pub(crate) absent: Absent,
    /// Keeps the value on the main thread, which made it.
    local: PhantomData<*const ()>,
}

impl Clone for NsScrollView {
    #[cfg_attr(rydshift, rydshift_tool::apple(identity))]
    fn clone(&self) -> Self {
        let _ = self.local;
        match self.absent {}
    }
}

impl NsScrollView {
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

    /// The value, where `object` is a `AppKit.NSScrollView`.
    #[cfg_attr(rydshift, rydshift_tool::apple(downcast))]
    pub fn downcast(object: &NsObject) -> Option<NsScrollView> {
        let _ = object;
        None
    }

    /// Whether `other` is the same object.
    #[cfg_attr(rydshift, rydshift_tool::apple(identical))]
    pub fn identical(&self, other: &NsScrollView) -> bool {
        let _ = other;
        match self.absent {}
    }
}

impl NsScrollView {
    /// `AppKit.NSScrollView.init(frame:)`.
    #[cfg_attr(rydshift, rydshift_tool::apple(init = "init(frame:)"))]
    pub fn with_frame(main: MainThread, frame_rect: CgRect) -> NsScrollView {
        let _ = frame_rect;
        main.never()
    }

    /// `AppKit.NSScrollView.init(coder:)`.
    #[cfg_attr(rydshift, rydshift_tool::apple(init = "init(coder:)"))]
    pub fn with_coder(main: MainThread, coder: &NsCoder) -> Option<NsScrollView> {
        let _ = coder;
        main.never()
    }

    /// `AppKit.NSScrollView.documentVisibleRect`.
    #[cfg_attr(rydshift, rydshift_tool::apple(property = "documentVisibleRect"))]
    pub fn document_visible_rect(&self) -> CgRect {
        match self.absent {}
    }

    /// `AppKit.NSScrollView.contentSize`.
    #[cfg_attr(rydshift, rydshift_tool::apple(property = "contentSize"))]
    pub fn content_size(&self) -> CgSize {
        match self.absent {}
    }

    /// `AppKit.NSScrollView.documentView`.
    #[cfg_attr(rydshift, rydshift_tool::apple(property = "documentView"))]
    pub fn document_view(&self) -> Option<NsView> {
        match self.absent {}
    }

    /// Sets `AppKit.NSScrollView.documentView`.
    #[cfg_attr(rydshift, rydshift_tool::apple(property = "documentView", set))]
    pub fn set_document_view(&self, value: Option<&NsView>) {
        let _ = value;
        match self.absent {}
    }

    /// Sets `AppKit.NSScrollView.contentView`.
    #[cfg_attr(rydshift, rydshift_tool::apple(property = "contentView", set))]
    pub fn set_content_view(&self, value: &NsClipView) {
        let _ = value;
        match self.absent {}
    }

    /// `AppKit.NSScrollView.documentCursor`.
    #[cfg_attr(rydshift, rydshift_tool::apple(property = "documentCursor"))]
    pub fn document_cursor(&self) -> Option<NsCursor> {
        match self.absent {}
    }

    /// Sets `AppKit.NSScrollView.documentCursor`.
    #[cfg_attr(rydshift, rydshift_tool::apple(property = "documentCursor", set))]
    pub fn set_document_cursor(&self, value: Option<&NsCursor>) {
        let _ = value;
        match self.absent {}
    }

    /// `AppKit.NSScrollView.borderType`.
    #[cfg_attr(rydshift, rydshift_tool::apple(property = "borderType"))]
    pub fn border_type(&self) -> NsBorderType {
        match self.absent {}
    }
}

impl NsScrollView {
    /// Sets `AppKit.NSScrollView.borderType`.
    #[cfg_attr(rydshift, rydshift_tool::apple(property = "borderType", set))]
    pub fn set_border_type(&self, value: NsBorderType) {
        let _ = value;
        match self.absent {}
    }

    /// `AppKit.NSScrollView.backgroundColor`.
    #[cfg_attr(rydshift, rydshift_tool::apple(property = "backgroundColor"))]
    pub fn background_color(&self) -> NsColor {
        match self.absent {}
    }

    /// Sets `AppKit.NSScrollView.backgroundColor`.
    #[cfg_attr(rydshift, rydshift_tool::apple(property = "backgroundColor", set))]
    pub fn set_background_color(&self, value: &NsColor) {
        let _ = value;
        match self.absent {}
    }

    /// `AppKit.NSScrollView.drawsBackground`.
    #[cfg_attr(rydshift, rydshift_tool::apple(property = "drawsBackground"))]
    pub fn draws_background(&self) -> bool {
        match self.absent {}
    }

    /// Sets `AppKit.NSScrollView.drawsBackground`.
    #[cfg_attr(rydshift, rydshift_tool::apple(property = "drawsBackground", set))]
    pub fn set_draws_background(&self, value: bool) {
        let _ = value;
        match self.absent {}
    }

    /// `AppKit.NSScrollView.hasVerticalScroller`.
    #[cfg_attr(rydshift, rydshift_tool::apple(property = "hasVerticalScroller"))]
    pub fn has_vertical_scroller(&self) -> bool {
        match self.absent {}
    }

    /// Sets `AppKit.NSScrollView.hasVerticalScroller`.
    #[cfg_attr(rydshift, rydshift_tool::apple(property = "hasVerticalScroller", set))]
    pub fn set_has_vertical_scroller(&self, value: bool) {
        let _ = value;
        match self.absent {}
    }

    /// `AppKit.NSScrollView.hasHorizontalScroller`.
    #[cfg_attr(rydshift, rydshift_tool::apple(property = "hasHorizontalScroller"))]
    pub fn has_horizontal_scroller(&self) -> bool {
        match self.absent {}
    }

    /// Sets `AppKit.NSScrollView.hasHorizontalScroller`.
    #[cfg_attr(
        rydshift,
        rydshift_tool::apple(property = "hasHorizontalScroller", set)
    )]
    pub fn set_has_horizontal_scroller(&self, value: bool) {
        let _ = value;
        match self.absent {}
    }

    /// `AppKit.NSScrollView.verticalScroller`.
    #[cfg_attr(rydshift, rydshift_tool::apple(property = "verticalScroller"))]
    pub fn vertical_scroller(&self) -> Option<NsScroller> {
        match self.absent {}
    }
}
