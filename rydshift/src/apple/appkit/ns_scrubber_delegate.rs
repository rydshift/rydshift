// AppKit, the Mac's interface.
//
// Written by `tooling/apple/` from the symbol graphs of Xcode build 17F42's SDKs:
// `pixi run generate:apple` writes it again; never edit it.

/// `AppKit.NSScrubberDelegate`, which a type conforms to through an adapter: `AnyNsScrubberDelegate::new`.
#[cfg_attr(rydshift, rydshift_tool::apple(adapter = "AppKit.NSScrubberDelegate"))]
pub trait NsScrubberDelegate: Sized + 'static {
    /// `AppKit.NSScrubberDelegate.didBeginInteracting(with:)`.
    #[cfg_attr(
        rydshift,
        rydshift_tool::apple(requirement = "didBeginInteracting(with:)")
    )]
    fn did_begin_interacting(&self, main: MainThread, scrubber: NsScrubber) {
        let _ = scrubber;
        main.never()
    }

    /// `AppKit.NSScrubberDelegate.didCancelInteracting(with:)`.
    #[cfg_attr(
        rydshift,
        rydshift_tool::apple(requirement = "didCancelInteracting(with:)")
    )]
    fn did_cancel_interacting(&self, main: MainThread, scrubber: NsScrubber) {
        let _ = scrubber;
        main.never()
    }

    /// `AppKit.NSScrubberDelegate.didFinishInteracting(with:)`.
    #[cfg_attr(
        rydshift,
        rydshift_tool::apple(requirement = "didFinishInteracting(with:)")
    )]
    fn did_finish_interacting(&self, main: MainThread, scrubber: NsScrubber) {
        let _ = scrubber;
        main.never()
    }

    /// `AppKit.NSScrubberDelegate.scrubber(_:didChangeVisibleRange:)`.
    #[cfg_attr(
        rydshift,
        rydshift_tool::apple(requirement = "scrubber(_:didChangeVisibleRange:)")
    )]
    fn scrubber_did_change_visible_range(
        &self,
        main: MainThread,
        scrubber: NsScrubber,
        visible_range: NsRange,
    ) {
        let _ = (scrubber, visible_range);
        main.never()
    }

    /// `AppKit.NSScrubberDelegate.scrubber(_:didHighlightItemAt:)`.
    #[cfg_attr(
        rydshift,
        rydshift_tool::apple(requirement = "scrubber(_:didHighlightItemAt:)")
    )]
    fn scrubber_did_highlight_item_at(
        &self,
        main: MainThread,
        scrubber: NsScrubber,
        highlighted_index: isize,
    ) {
        let _ = (scrubber, highlighted_index);
        main.never()
    }

    /// `AppKit.NSScrubberDelegate.scrubber(_:didSelectItemAt:)`.
    #[cfg_attr(
        rydshift,
        rydshift_tool::apple(requirement = "scrubber(_:didSelectItemAt:)")
    )]
    fn scrubber_did_select_item_at(
        &self,
        main: MainThread,
        scrubber: NsScrubber,
        selected_index: isize,
    ) {
        let _ = (scrubber, selected_index);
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

/// `any AppKit.NSScrubberFlowLayoutDelegate`.
#[cfg_attr(
    rydshift,
    rydshift_tool::apple(protocol = "AppKit.NSScrubberFlowLayoutDelegate")
)]
pub struct AnyNsScrubberFlowLayoutDelegate {
    pub(crate) absent: Absent,
}

impl Clone for AnyNsScrubberFlowLayoutDelegate {
    #[cfg_attr(rydshift, rydshift_tool::apple(identity))]
    fn clone(&self) -> Self {
        match self.absent {}
    }
}

impl AnyNsScrubberFlowLayoutDelegate {
    /// Whether `other` is the same object.
    #[cfg_attr(rydshift, rydshift_tool::apple(identical))]
    pub fn identical(&self, other: &AnyNsScrubberFlowLayoutDelegate) -> bool {
        let _ = other;
        match self.absent {}
    }
}

impl AnyNsScrubberFlowLayoutDelegate {
    /// An object that conforms to `AppKit.NSScrubberFlowLayoutDelegate` by `value`'s impl of `NsScrubberFlowLayoutDelegate`, holding `value` until
    /// the platform and Rust let go of it.
    #[cfg_attr(rydshift, rydshift_tool::apple(adapt))]
    pub fn new<T: NsScrubberFlowLayoutDelegate>(
        main: MainThread,
        value: T,
    ) -> AnyNsScrubberFlowLayoutDelegate {
        let _ = value;
        main.never()
    }
}
