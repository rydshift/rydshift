// AppKit, the Mac's interface.
//
// Written by `tooling/apple/` from the symbol graphs of Xcode build 17F42's SDKs:
// `pixi run generate:apple` writes it again; never edit it.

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

impl NsScrubberLayout {
    /// `AppKit.NSScrubberLayout.shouldInvalidateLayoutForChange(fromVisibleRect:toVisibleRect:)`.
    #[cfg_attr(
        rydshift,
        rydshift_tool::apple(
            method = "shouldInvalidateLayoutForChange(fromVisibleRect:toVisibleRect:)"
        )
    )]
    pub fn should_invalidate_layout_for_change(
        &self,
        from_visible_rect: CgRect,
        to_visible_rect: CgRect,
    ) -> bool {
        let _ = (from_visible_rect, to_visible_rect);
        match self.absent {}
    }

    /// `AppKit.NSScrubberLayout.automaticallyMirrorsInRightToLeftLayout`.
    #[cfg_attr(
        rydshift,
        rydshift_tool::apple(property = "automaticallyMirrorsInRightToLeftLayout")
    )]
    pub fn automatically_mirrors_in_right_to_left_layout(&self) -> bool {
        match self.absent {}
    }
}

/// `AppKit.NSScrubberLayoutAttributes`.
#[cfg_attr(
    rydshift,
    rydshift_tool::apple(class = "AppKit.NSScrubberLayoutAttributes")
)]
pub struct NsScrubberLayoutAttributes {
    pub(crate) absent: Absent,
}

impl Clone for NsScrubberLayoutAttributes {
    #[cfg_attr(rydshift, rydshift_tool::apple(identity))]
    fn clone(&self) -> Self {
        match self.absent {}
    }
}

impl NsScrubberLayoutAttributes {
    /// The value as a `ObjectiveC.NSObject`, a class it descends from.
    #[cfg_attr(rydshift, rydshift_tool::apple(upcast))]
    pub fn as_ns_object(&self) -> NsObject {
        match self.absent {}
    }

    /// The value, where `object` is a `AppKit.NSScrubberLayoutAttributes`.
    #[cfg_attr(rydshift, rydshift_tool::apple(downcast))]
    pub fn downcast(object: &NsObject) -> Option<NsScrubberLayoutAttributes> {
        let _ = object;
        None
    }

    /// Whether `other` is the same object.
    #[cfg_attr(rydshift, rydshift_tool::apple(identical))]
    pub fn identical(&self, other: &NsScrubberLayoutAttributes) -> bool {
        let _ = other;
        match self.absent {}
    }
}

impl NsScrubberLayoutAttributes {
    /// `AppKit.NSScrubberLayoutAttributes.itemIndex`.
    #[cfg_attr(rydshift, rydshift_tool::apple(property = "itemIndex"))]
    pub fn item_index(&self) -> isize {
        match self.absent {}
    }

    /// Sets `AppKit.NSScrubberLayoutAttributes.itemIndex`.
    #[cfg_attr(rydshift, rydshift_tool::apple(property = "itemIndex", set))]
    pub fn set_item_index(&self, value: isize) {
        let _ = value;
        match self.absent {}
    }

    /// `AppKit.NSScrubberLayoutAttributes.frame`.
    #[cfg_attr(rydshift, rydshift_tool::apple(property = "frame"))]
    pub fn frame(&self) -> CgRect {
        match self.absent {}
    }

    /// Sets `AppKit.NSScrubberLayoutAttributes.frame`.
    #[cfg_attr(rydshift, rydshift_tool::apple(property = "frame", set))]
    pub fn set_frame(&self, value: CgRect) {
        let _ = value;
        match self.absent {}
    }

    /// `AppKit.NSScrubberLayoutAttributes.alpha`.
    #[cfg_attr(rydshift, rydshift_tool::apple(property = "alpha"))]
    pub fn alpha(&self) -> f64 {
        match self.absent {}
    }

    /// Sets `AppKit.NSScrubberLayoutAttributes.alpha`.
    #[cfg_attr(rydshift, rydshift_tool::apple(property = "alpha", set))]
    pub fn set_alpha(&self, value: f64) {
        let _ = value;
        match self.absent {}
    }

    /// `AppKit.NSScrubberLayoutAttributes.init(forItemAt:)`.
    #[cfg_attr(rydshift, rydshift_tool::apple(init = "init(forItemAt:)"))]
    pub fn with_for_item_at(platform: Platform, index: isize) -> NsScrubberLayoutAttributes {
        let _ = index;
        platform.never()
    }

    /// `AppKit.NSScrubberLayoutAttributes.init()`.
    #[cfg_attr(rydshift, rydshift_tool::apple(init = "init()"))]
    pub fn new(platform: Platform) -> NsScrubberLayoutAttributes {
        platform.never()
    }
}

/// `AppKit.NSScrubber.Mode`.
#[cfg_attr(rydshift, rydshift_tool::apple(cases = "AppKit.NSScrubber.Mode"))]
#[derive(Clone, Copy, PartialEq, Eq, Hash, Debug)]
pub enum NsScrubberMode {
    #[cfg_attr(rydshift, rydshift_tool::apple(case = "fixed"))]
    Fixed,
    #[cfg_attr(rydshift, rydshift_tool::apple(case = "free"))]
    Free,
}
