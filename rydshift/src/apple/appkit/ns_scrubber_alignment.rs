// AppKit, the Mac's interface.
//
// Written by `tooling/apple/` from the symbol graphs of Xcode build 17F42's SDKs:
// `pixi run generate:apple` writes it again; never edit it.

/// `AppKit.NSScrubber.Alignment`.
#[cfg_attr(rydshift, rydshift_tool::apple(cases = "AppKit.NSScrubber.Alignment"))]
#[derive(Clone, Copy, PartialEq, Eq, Hash, Debug)]
pub enum NsScrubberAlignment {
    #[cfg_attr(rydshift, rydshift_tool::apple(case = "none"))]
    None,
    #[cfg_attr(rydshift, rydshift_tool::apple(case = "leading"))]
    Leading,
    #[cfg_attr(rydshift, rydshift_tool::apple(case = "trailing"))]
    Trailing,
    #[cfg_attr(rydshift, rydshift_tool::apple(case = "center"))]
    Center,
}

/// `AppKit.NSScrubberArrangedView`.
#[cfg_attr(
    rydshift,
    rydshift_tool::apple(class = "AppKit.NSScrubberArrangedView", main_actor)
)]
pub struct NsScrubberArrangedView {
    pub(crate) absent: Absent,
    /// Keeps the value on the main thread, which made it.
    local: PhantomData<*const ()>,
}

impl Clone for NsScrubberArrangedView {
    #[cfg_attr(rydshift, rydshift_tool::apple(identity))]
    fn clone(&self) -> Self {
        let _ = self.local;
        match self.absent {}
    }
}

impl NsScrubberArrangedView {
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

    /// The value, where `object` is a `AppKit.NSScrubberArrangedView`.
    #[cfg_attr(rydshift, rydshift_tool::apple(downcast))]
    pub fn downcast(object: &NsObject) -> Option<NsScrubberArrangedView> {
        let _ = object;
        None
    }

    /// Whether `other` is the same object.
    #[cfg_attr(rydshift, rydshift_tool::apple(identical))]
    pub fn identical(&self, other: &NsScrubberArrangedView) -> bool {
        let _ = other;
        match self.absent {}
    }
}

impl NsScrubberArrangedView {
    /// `AppKit.NSScrubberArrangedView.isSelected`.
    #[cfg_attr(rydshift, rydshift_tool::apple(property = "isSelected"))]
    pub fn is_selected(&self) -> bool {
        match self.absent {}
    }

    /// Sets `AppKit.NSScrubberArrangedView.isSelected`.
    #[cfg_attr(rydshift, rydshift_tool::apple(property = "isSelected", set))]
    pub fn set_is_selected(&self, value: bool) {
        let _ = value;
        match self.absent {}
    }

    /// `AppKit.NSScrubberArrangedView.isHighlighted`.
    #[cfg_attr(rydshift, rydshift_tool::apple(property = "isHighlighted"))]
    pub fn is_highlighted(&self) -> bool {
        match self.absent {}
    }

    /// Sets `AppKit.NSScrubberArrangedView.isHighlighted`.
    #[cfg_attr(rydshift, rydshift_tool::apple(property = "isHighlighted", set))]
    pub fn set_is_highlighted(&self, value: bool) {
        let _ = value;
        match self.absent {}
    }

    /// `AppKit.NSScrubberArrangedView.apply(_:)`.
    #[cfg_attr(rydshift, rydshift_tool::apple(method = "apply(_:)"))]
    pub fn apply(&self, layout_attributes: &NsScrubberLayoutAttributes) {
        let _ = layout_attributes;
        match self.absent {}
    }

    /// `AppKit.NSScrubberArrangedView.init(frame:)`.
    #[cfg_attr(rydshift, rydshift_tool::apple(init = "init(frame:)"))]
    pub fn with_frame(main: MainThread, frame_rect: CgRect) -> NsScrubberArrangedView {
        let _ = frame_rect;
        main.never()
    }

    /// `AppKit.NSScrubberArrangedView.init(coder:)`.
    #[cfg_attr(rydshift, rydshift_tool::apple(init = "init(coder:)"))]
    pub fn with_coder(main: MainThread, coder: &NsCoder) -> Option<NsScrubberArrangedView> {
        let _ = coder;
        main.never()
    }

    /// `AppKit.NSScrubberArrangedView.init()`.
    #[cfg_attr(rydshift, rydshift_tool::apple(init = "init()"))]
    pub fn new(main: MainThread) -> NsScrubberArrangedView {
        main.never()
    }
}

/// `AppKit.NSScrubberFlowLayout`.
#[cfg_attr(
    rydshift,
    rydshift_tool::apple(class = "AppKit.NSScrubberFlowLayout", main_actor)
)]
pub struct NsScrubberFlowLayout {
    pub(crate) absent: Absent,
    /// Keeps the value on the main thread, which made it.
    local: PhantomData<*const ()>,
}

impl Clone for NsScrubberFlowLayout {
    #[cfg_attr(rydshift, rydshift_tool::apple(identity))]
    fn clone(&self) -> Self {
        let _ = self.local;
        match self.absent {}
    }
}

impl NsScrubberFlowLayout {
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

    /// The value, where `object` is a `AppKit.NSScrubberFlowLayout`.
    #[cfg_attr(rydshift, rydshift_tool::apple(downcast))]
    pub fn downcast(object: &NsObject) -> Option<NsScrubberFlowLayout> {
        let _ = object;
        None
    }

    /// Whether `other` is the same object.
    #[cfg_attr(rydshift, rydshift_tool::apple(identical))]
    pub fn identical(&self, other: &NsScrubberFlowLayout) -> bool {
        let _ = other;
        match self.absent {}
    }
}

impl NsScrubberFlowLayout {
    /// `AppKit.NSScrubberFlowLayout.itemSpacing`.
    #[cfg_attr(rydshift, rydshift_tool::apple(property = "itemSpacing"))]
    pub fn item_spacing(&self) -> f64 {
        match self.absent {}
    }

    /// Sets `AppKit.NSScrubberFlowLayout.itemSpacing`.
    #[cfg_attr(rydshift, rydshift_tool::apple(property = "itemSpacing", set))]
    pub fn set_item_spacing(&self, value: f64) {
        let _ = value;
        match self.absent {}
    }

    /// `AppKit.NSScrubberFlowLayout.itemSize`.
    #[cfg_attr(rydshift, rydshift_tool::apple(property = "itemSize"))]
    pub fn item_size(&self) -> CgSize {
        match self.absent {}
    }

    /// Sets `AppKit.NSScrubberFlowLayout.itemSize`.
    #[cfg_attr(rydshift, rydshift_tool::apple(property = "itemSize", set))]
    pub fn set_item_size(&self, value: CgSize) {
        let _ = value;
        match self.absent {}
    }

    /// `AppKit.NSScrubberFlowLayout.invalidateLayoutForItems(at:)`.
    #[cfg_attr(
        rydshift,
        rydshift_tool::apple(method = "invalidateLayoutForItems(at:)")
    )]
    pub fn invalidate_layout_for_items(&self, invalid_item_indexes: &IndexSet) {
        let _ = invalid_item_indexes;
        match self.absent {}
    }

    /// `AppKit.NSScrubberFlowLayout.init()`.
    #[cfg_attr(rydshift, rydshift_tool::apple(init = "init()"))]
    pub fn new(main: MainThread) -> NsScrubberFlowLayout {
        main.never()
    }

    /// `AppKit.NSScrubberFlowLayout.init(coder:)`.
    #[cfg_attr(rydshift, rydshift_tool::apple(init = "init(coder:)"))]
    pub fn with_coder(main: MainThread, coder: &NsCoder) -> NsScrubberFlowLayout {
        let _ = coder;
        main.never()
    }
}
