// AppKit, the Mac's interface.
//
// Written by `tooling/apple/` from the symbol graphs of Xcode build 17F42's SDKs:
// `pixi run generate:apple` writes it again; never edit it.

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

    /// `AppKit.NSScrubberLayout.encode(with:)`.
    #[cfg_attr(rydshift, rydshift_tool::apple(method = "encode(with:)"))]
    pub fn encode(&self, coder: &NsCoder) {
        let _ = coder;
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
#[cfg_attr(rydshift, rydshift_tool::apple(raw = "AppKit.NSScrubber.Mode"))]
#[derive(Clone, Copy, PartialEq, Eq, Hash, Debug)]
pub struct NsScrubberMode(pub isize);

impl NsScrubberMode {
    /// `AppKit.NSScrubber.Mode.fixed`.
    pub const FIXED: NsScrubberMode = NsScrubberMode(0);

    /// `AppKit.NSScrubber.Mode.free`.
    pub const FREE: NsScrubberMode = NsScrubberMode(1);
}

/// `AppKit.NSScrubberProportionalLayout`.
#[cfg_attr(
    rydshift,
    rydshift_tool::apple(class = "AppKit.NSScrubberProportionalLayout", main_actor)
)]
pub struct NsScrubberProportionalLayout {
    pub(crate) absent: Absent,
    /// Keeps the value on the main thread, which made it.
    local: PhantomData<*const ()>,
}

impl Clone for NsScrubberProportionalLayout {
    #[cfg_attr(rydshift, rydshift_tool::apple(identity))]
    fn clone(&self) -> Self {
        let _ = self.local;
        match self.absent {}
    }
}

impl NsScrubberProportionalLayout {
    /// The value as a `AppKit.NSScrubberLayout`, a class it descends from.
    #[cfg_attr(rydshift, rydshift_tool::apple(upcast))]
    pub fn as_ns_scrubber_layout(&self) -> NsScrubberLayout {
        match self.absent {}
    }

    /// The value as a `ObjectiveC.NSObject`, a class it descends from.
    #[cfg_attr(rydshift, rydshift_tool::apple(upcast))]
    pub fn as_ns_object(&self) -> NsObject {
        match self.absent {}
    }

    /// The value, where `object` is a `AppKit.NSScrubberProportionalLayout`.
    #[cfg_attr(rydshift, rydshift_tool::apple(downcast))]
    pub fn downcast(object: &NsObject) -> Option<NsScrubberProportionalLayout> {
        let _ = object;
        None
    }

    /// Whether `other` is the same object.
    #[cfg_attr(rydshift, rydshift_tool::apple(identical))]
    pub fn identical(&self, other: &NsScrubberProportionalLayout) -> bool {
        let _ = other;
        match self.absent {}
    }
}
