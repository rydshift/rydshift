// AppKit, the Mac's interface.
//
// Written by `tooling/apple/` from the symbol graphs of Xcode build 17F42's SDKs:
// `pixi run generate:apple` writes it again; never edit it.

impl NsScrubberProportionalLayout {
    /// `AppKit.NSScrubberProportionalLayout.numberOfVisibleItems`.
    #[cfg_attr(rydshift, rydshift_tool::apple(property = "numberOfVisibleItems"))]
    pub fn number_of_visible_items(&self) -> isize {
        match self.absent {}
    }

    /// Sets `AppKit.NSScrubberProportionalLayout.numberOfVisibleItems`.
    #[cfg_attr(rydshift, rydshift_tool::apple(property = "numberOfVisibleItems", set))]
    pub fn set_number_of_visible_items(&self, value: isize) {
        let _ = value;
        match self.absent {}
    }

    /// `AppKit.NSScrubberProportionalLayout.init(numberOfVisibleItems:)`.
    #[cfg_attr(rydshift, rydshift_tool::apple(init = "init(numberOfVisibleItems:)"))]
    pub fn with_number_of_visible_items(
        main: MainThread,
        number_of_visible_items: isize,
    ) -> NsScrubberProportionalLayout {
        let _ = number_of_visible_items;
        main.never()
    }

    /// `AppKit.NSScrubberProportionalLayout.init(coder:)`.
    #[cfg_attr(rydshift, rydshift_tool::apple(init = "init(coder:)"))]
    pub fn with_coder(main: MainThread, coder: &NsCoder) -> NsScrubberProportionalLayout {
        let _ = coder;
        main.never()
    }

    /// `AppKit.NSScrubberProportionalLayout.init()`.
    #[cfg_attr(rydshift, rydshift_tool::apple(init = "init()"))]
    pub fn new(main: MainThread) -> NsScrubberProportionalLayout {
        main.never()
    }
}

/// `AppKit.NSScrubberSelectionStyle`.
#[cfg_attr(
    rydshift,
    rydshift_tool::apple(class = "AppKit.NSScrubberSelectionStyle", main_actor)
)]
pub struct NsScrubberSelectionStyle {
    pub(crate) absent: Absent,
    /// Keeps the value on the main thread, which made it.
    local: PhantomData<*const ()>,
}

impl Clone for NsScrubberSelectionStyle {
    #[cfg_attr(rydshift, rydshift_tool::apple(identity))]
    fn clone(&self) -> Self {
        let _ = self.local;
        match self.absent {}
    }
}

impl NsScrubberSelectionStyle {
    /// The value as a `ObjectiveC.NSObject`, a class it descends from.
    #[cfg_attr(rydshift, rydshift_tool::apple(upcast))]
    pub fn as_ns_object(&self) -> NsObject {
        match self.absent {}
    }

    /// The value, where `object` is a `AppKit.NSScrubberSelectionStyle`.
    #[cfg_attr(rydshift, rydshift_tool::apple(downcast))]
    pub fn downcast(object: &NsObject) -> Option<NsScrubberSelectionStyle> {
        let _ = object;
        None
    }

    /// Whether `other` is the same object.
    #[cfg_attr(rydshift, rydshift_tool::apple(identical))]
    pub fn identical(&self, other: &NsScrubberSelectionStyle) -> bool {
        let _ = other;
        match self.absent {}
    }
}

impl NsScrubberSelectionStyle {
    /// `AppKit.NSScrubberSelectionStyle.outlineOverlay`.
    #[cfg_attr(rydshift, rydshift_tool::apple(static_property = "outlineOverlay"))]
    pub fn outline_overlay(main: MainThread) -> NsScrubberSelectionStyle {
        main.never()
    }

    /// `AppKit.NSScrubberSelectionStyle.roundedBackground`.
    #[cfg_attr(rydshift, rydshift_tool::apple(static_property = "roundedBackground"))]
    pub fn rounded_background(main: MainThread) -> NsScrubberSelectionStyle {
        main.never()
    }

    /// `AppKit.NSScrubberSelectionStyle.init()`.
    #[cfg_attr(rydshift, rydshift_tool::apple(init = "init()"))]
    pub fn new(main: MainThread) -> NsScrubberSelectionStyle {
        main.never()
    }

    /// `AppKit.NSScrubberSelectionStyle.init(coder:)`.
    #[cfg_attr(rydshift, rydshift_tool::apple(init = "init(coder:)"))]
    pub fn with_coder(main: MainThread, coder: &NsCoder) -> NsScrubberSelectionStyle {
        let _ = coder;
        main.never()
    }

    /// `AppKit.NSScrubberSelectionStyle.makeSelectionView()`.
    #[cfg_attr(rydshift, rydshift_tool::apple(method = "makeSelectionView()"))]
    pub fn make_selection_view(&self) -> Option<NsScrubberSelectionView> {
        match self.absent {}
    }

    /// `AppKit.NSScrubberSelectionStyle.encode(with:)`.
    #[cfg_attr(rydshift, rydshift_tool::apple(method = "encode(with:)"))]
    pub fn encode(&self, coder: &NsCoder) {
        let _ = coder;
        match self.absent {}
    }
}

/// `AppKit.NSScrubberSelectionView`.
#[cfg_attr(
    rydshift,
    rydshift_tool::apple(class = "AppKit.NSScrubberSelectionView", main_actor)
)]
pub struct NsScrubberSelectionView {
    pub(crate) absent: Absent,
    /// Keeps the value on the main thread, which made it.
    local: PhantomData<*const ()>,
}

impl Clone for NsScrubberSelectionView {
    #[cfg_attr(rydshift, rydshift_tool::apple(identity))]
    fn clone(&self) -> Self {
        let _ = self.local;
        match self.absent {}
    }
}

impl NsScrubberSelectionView {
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

    /// The value, where `object` is a `AppKit.NSScrubberSelectionView`.
    #[cfg_attr(rydshift, rydshift_tool::apple(downcast))]
    pub fn downcast(object: &NsObject) -> Option<NsScrubberSelectionView> {
        let _ = object;
        None
    }

    /// Whether `other` is the same object.
    #[cfg_attr(rydshift, rydshift_tool::apple(identical))]
    pub fn identical(&self, other: &NsScrubberSelectionView) -> bool {
        let _ = other;
        match self.absent {}
    }
}

impl NsScrubberSelectionView {
    /// `AppKit.NSScrubberSelectionView.init(frame:)`.
    #[cfg_attr(rydshift, rydshift_tool::apple(init = "init(frame:)"))]
    pub fn with_frame(main: MainThread, frame_rect: CgRect) -> NsScrubberSelectionView {
        let _ = frame_rect;
        main.never()
    }

    /// `AppKit.NSScrubberSelectionView.init(coder:)`.
    #[cfg_attr(rydshift, rydshift_tool::apple(init = "init(coder:)"))]
    pub fn with_coder(main: MainThread, coder: &NsCoder) -> Option<NsScrubberSelectionView> {
        let _ = coder;
        main.never()
    }

    /// `AppKit.NSScrubberSelectionView.init()`.
    #[cfg_attr(rydshift, rydshift_tool::apple(init = "init()"))]
    pub fn new(main: MainThread) -> NsScrubberSelectionView {
        main.never()
    }
}
