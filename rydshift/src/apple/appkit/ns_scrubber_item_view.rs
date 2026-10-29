// AppKit, the Mac's interface.
//
// Written by `tooling/apple/` from the symbol graphs of Xcode build 17F42's SDKs:
// `pixi run generate:apple` writes it again; never edit it.

/// `AppKit.NSScrubberItemView`.
#[cfg_attr(
    rydshift,
    rydshift_tool::apple(class = "AppKit.NSScrubberItemView", main_actor)
)]
pub struct NsScrubberItemView {
    pub(crate) absent: Absent,
    /// Keeps the value on the main thread, which made it.
    local: PhantomData<*const ()>,
}

impl Clone for NsScrubberItemView {
    #[cfg_attr(rydshift, rydshift_tool::apple(identity))]
    fn clone(&self) -> Self {
        let _ = self.local;
        match self.absent {}
    }
}

impl NsScrubberItemView {
    /// The value as a `AppKit.NSScrubberArrangedView`, a class it descends from.
    #[cfg_attr(rydshift, rydshift_tool::apple(upcast))]
    pub fn as_ns_scrubber_arranged_view(&self) -> NsScrubberArrangedView {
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

    /// The value, where `object` is a `AppKit.NSScrubberItemView`.
    #[cfg_attr(rydshift, rydshift_tool::apple(downcast))]
    pub fn downcast(object: &NsObject) -> Option<NsScrubberItemView> {
        let _ = object;
        None
    }

    /// Whether `other` is the same object.
    #[cfg_attr(rydshift, rydshift_tool::apple(identical))]
    pub fn identical(&self, other: &NsScrubberItemView) -> bool {
        let _ = other;
        match self.absent {}
    }
}

impl NsScrubberItemView {
    /// `AppKit.NSScrubberItemView.init(frame:)`.
    #[cfg_attr(rydshift, rydshift_tool::apple(init = "init(frame:)"))]
    pub fn with_frame(main: MainThread, frame_rect: CgRect) -> NsScrubberItemView {
        let _ = frame_rect;
        main.never()
    }

    /// `AppKit.NSScrubberItemView.init(coder:)`.
    #[cfg_attr(rydshift, rydshift_tool::apple(init = "init(coder:)"))]
    pub fn with_coder(main: MainThread, coder: &NsCoder) -> Option<NsScrubberItemView> {
        let _ = coder;
        main.never()
    }

    /// `AppKit.NSScrubberItemView.init()`.
    #[cfg_attr(rydshift, rydshift_tool::apple(init = "init()"))]
    pub fn new(main: MainThread) -> NsScrubberItemView {
        main.never()
    }
}

/// `AppKit.NSScrubberLayout`.
#[cfg_attr(
    rydshift,
    rydshift_tool::apple(class = "AppKit.NSScrubberLayout", main_actor)
)]
pub struct NsScrubberLayout {
    pub(crate) absent: Absent,
    /// Keeps the value on the main thread, which made it.
    local: PhantomData<*const ()>,
}

impl Clone for NsScrubberLayout {
    #[cfg_attr(rydshift, rydshift_tool::apple(identity))]
    fn clone(&self) -> Self {
        let _ = self.local;
        match self.absent {}
    }
}

impl NsScrubberLayout {
    /// The value as a `ObjectiveC.NSObject`, a class it descends from.
    #[cfg_attr(rydshift, rydshift_tool::apple(upcast))]
    pub fn as_ns_object(&self) -> NsObject {
        match self.absent {}
    }

    /// The value, where `object` is a `AppKit.NSScrubberLayout`.
    #[cfg_attr(rydshift, rydshift_tool::apple(downcast))]
    pub fn downcast(object: &NsObject) -> Option<NsScrubberLayout> {
        let _ = object;
        None
    }

    /// Whether `other` is the same object.
    #[cfg_attr(rydshift, rydshift_tool::apple(identical))]
    pub fn identical(&self, other: &NsScrubberLayout) -> bool {
        let _ = other;
        match self.absent {}
    }
}

impl NsScrubberLayout {
    /// `AppKit.NSScrubberLayout.scrubber`.
    #[cfg_attr(rydshift, rydshift_tool::apple(property = "scrubber"))]
    pub fn scrubber(&self) -> Option<NsScrubber> {
        match self.absent {}
    }

    /// `AppKit.NSScrubberLayout.visibleRect`.
    #[cfg_attr(rydshift, rydshift_tool::apple(property = "visibleRect"))]
    pub fn visible_rect(&self) -> CgRect {
        match self.absent {}
    }

    /// `AppKit.NSScrubberLayout.init()`.
    #[cfg_attr(rydshift, rydshift_tool::apple(init = "init()"))]
    pub fn new(main: MainThread) -> NsScrubberLayout {
        main.never()
    }

    /// `AppKit.NSScrubberLayout.init(coder:)`.
    #[cfg_attr(rydshift, rydshift_tool::apple(init = "init(coder:)"))]
    pub fn with_coder(main: MainThread, coder: &NsCoder) -> NsScrubberLayout {
        let _ = coder;
        main.never()
    }

    /// `AppKit.NSScrubberLayout.invalidateLayout()`.
    #[cfg_attr(rydshift, rydshift_tool::apple(method = "invalidateLayout()"))]
    pub fn invalidate_layout(&self) {
        match self.absent {}
    }

    /// `AppKit.NSScrubberLayout.prepare()`.
    #[cfg_attr(rydshift, rydshift_tool::apple(method = "prepare()"))]
    pub fn prepare(&self) {
        match self.absent {}
    }

    /// `AppKit.NSScrubberLayout.scrubberContentSize`.
    #[cfg_attr(rydshift, rydshift_tool::apple(property = "scrubberContentSize"))]
    pub fn scrubber_content_size(&self) -> CgSize {
        match self.absent {}
    }

    /// `AppKit.NSScrubberLayout.layoutAttributesForItem(at:)`.
    #[cfg_attr(
        rydshift,
        rydshift_tool::apple(method = "layoutAttributesForItem(at:)")
    )]
    pub fn layout_attributes_for_item(&self, index: isize) -> Option<NsScrubberLayoutAttributes> {
        let _ = index;
        match self.absent {}
    }

    /// `AppKit.NSScrubberLayout.shouldInvalidateLayoutForSelectionChange`.
    #[cfg_attr(
        rydshift,
        rydshift_tool::apple(property = "shouldInvalidateLayoutForSelectionChange")
    )]
    pub fn should_invalidate_layout_for_selection_change(&self) -> bool {
        match self.absent {}
    }

    /// `AppKit.NSScrubberLayout.shouldInvalidateLayoutForHighlightChange`.
    #[cfg_attr(
        rydshift,
        rydshift_tool::apple(property = "shouldInvalidateLayoutForHighlightChange")
    )]
    pub fn should_invalidate_layout_for_highlight_change(&self) -> bool {
        match self.absent {}
    }
}
