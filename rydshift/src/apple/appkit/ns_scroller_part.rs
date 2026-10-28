// AppKit, the Mac's interface.
//
// Written by `tooling/apple/` from the symbol graphs of Xcode build 17F42's SDKs:
// `pixi run generate:apple` writes it again; never edit it.

/// `AppKit.NSScroller.Part`.
#[cfg_attr(rydshift, rydshift_tool::apple(cases = "AppKit.NSScroller.Part"))]
#[derive(Clone, Copy, PartialEq, Eq, Hash, Debug)]
pub enum NsScrollerPart {
    #[cfg_attr(rydshift, rydshift_tool::apple(case = "noPart"))]
    NoPart,
    #[cfg_attr(rydshift, rydshift_tool::apple(case = "decrementPage"))]
    DecrementPage,
    #[cfg_attr(rydshift, rydshift_tool::apple(case = "knob"))]
    Knob,
    #[cfg_attr(rydshift, rydshift_tool::apple(case = "incrementPage"))]
    IncrementPage,
    #[cfg_attr(rydshift, rydshift_tool::apple(case = "knobSlot"))]
    KnobSlot,
}

/// `AppKit.NSScroller.Style`.
#[cfg_attr(rydshift, rydshift_tool::apple(cases = "AppKit.NSScroller.Style"))]
#[derive(Clone, Copy, PartialEq, Eq, Hash, Debug)]
pub enum NsScrollerStyle {
    #[cfg_attr(rydshift, rydshift_tool::apple(case = "legacy"))]
    Legacy,
    #[cfg_attr(rydshift, rydshift_tool::apple(case = "overlay"))]
    Overlay,
}

/// `AppKit.NSScroller.UsableParts`.
#[cfg_attr(
    rydshift,
    rydshift_tool::apple(cases = "AppKit.NSScroller.UsableParts")
)]
#[derive(Clone, Copy, PartialEq, Eq, Hash, Debug)]
pub enum NsScrollerUsableParts {
    #[cfg_attr(rydshift, rydshift_tool::apple(case = "noScrollerParts"))]
    NoScrollerParts,
    #[cfg_attr(rydshift, rydshift_tool::apple(case = "allScrollerParts"))]
    AllScrollerParts,
}

/// `AppKit.NSScrubber`.
#[cfg_attr(
    rydshift,
    rydshift_tool::apple(class = "AppKit.NSScrubber", main_actor)
)]
pub struct NsScrubber {
    pub(crate) absent: Absent,
    /// Keeps the value on the main thread, which made it.
    local: PhantomData<*const ()>,
}

impl Clone for NsScrubber {
    #[cfg_attr(rydshift, rydshift_tool::apple(identity))]
    fn clone(&self) -> Self {
        let _ = self.local;
        match self.absent {}
    }
}

impl NsScrubber {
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

    /// The value, where `object` is a `AppKit.NSScrubber`.
    #[cfg_attr(rydshift, rydshift_tool::apple(downcast))]
    pub fn downcast(object: &NsObject) -> Option<NsScrubber> {
        let _ = object;
        None
    }

    /// Whether `other` is the same object.
    #[cfg_attr(rydshift, rydshift_tool::apple(identical))]
    pub fn identical(&self, other: &NsScrubber) -> bool {
        let _ = other;
        match self.absent {}
    }
}

impl NsScrubber {
    /// `AppKit.NSScrubber.scrubberLayout`.
    #[cfg_attr(rydshift, rydshift_tool::apple(property = "scrubberLayout"))]
    pub fn scrubber_layout(&self) -> NsScrubberLayout {
        match self.absent {}
    }

    /// Sets `AppKit.NSScrubber.scrubberLayout`.
    #[cfg_attr(rydshift, rydshift_tool::apple(property = "scrubberLayout", set))]
    pub fn set_scrubber_layout(&self, value: &NsScrubberLayout) {
        let _ = value;
        match self.absent {}
    }

    /// `AppKit.NSScrubber.numberOfItems`.
    #[cfg_attr(rydshift, rydshift_tool::apple(property = "numberOfItems"))]
    pub fn number_of_items(&self) -> isize {
        match self.absent {}
    }

    /// `AppKit.NSScrubber.highlightedIndex`.
    #[cfg_attr(rydshift, rydshift_tool::apple(property = "highlightedIndex"))]
    pub fn highlighted_index(&self) -> isize {
        match self.absent {}
    }

    /// `AppKit.NSScrubber.selectedIndex`.
    #[cfg_attr(rydshift, rydshift_tool::apple(property = "selectedIndex"))]
    pub fn selected_index(&self) -> isize {
        match self.absent {}
    }

    /// Sets `AppKit.NSScrubber.selectedIndex`.
    #[cfg_attr(rydshift, rydshift_tool::apple(property = "selectedIndex", set))]
    pub fn set_selected_index(&self, value: isize) {
        let _ = value;
        match self.absent {}
    }

    /// `AppKit.NSScrubber.mode`.
    #[cfg_attr(rydshift, rydshift_tool::apple(property = "mode"))]
    pub fn mode(&self) -> NsScrubberMode {
        match self.absent {}
    }

    /// Sets `AppKit.NSScrubber.mode`.
    #[cfg_attr(rydshift, rydshift_tool::apple(property = "mode", set))]
    pub fn set_mode(&self, value: NsScrubberMode) {
        let _ = value;
        match self.absent {}
    }

    /// `AppKit.NSScrubber.itemAlignment`.
    #[cfg_attr(rydshift, rydshift_tool::apple(property = "itemAlignment"))]
    pub fn item_alignment(&self) -> NsScrubberAlignment {
        match self.absent {}
    }

    /// Sets `AppKit.NSScrubber.itemAlignment`.
    #[cfg_attr(rydshift, rydshift_tool::apple(property = "itemAlignment", set))]
    pub fn set_item_alignment(&self, value: NsScrubberAlignment) {
        let _ = value;
        match self.absent {}
    }
}
