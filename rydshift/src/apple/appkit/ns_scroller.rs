// AppKit, the Mac's interface.
//
// Written by `tooling/apple/` from the symbol graphs of Xcode build 17F42's SDKs:
// `pixi run generate:apple` writes it again; never edit it.

/// `AppKit.NSScroller`.
#[cfg_attr(
    rydshift,
    rydshift_tool::apple(class = "AppKit.NSScroller", main_actor)
)]
pub struct NsScroller {
    pub(crate) absent: Absent,
    /// Keeps the value on the main thread, which made it.
    local: PhantomData<*const ()>,
}

impl Clone for NsScroller {
    #[cfg_attr(rydshift, rydshift_tool::apple(identity))]
    fn clone(&self) -> Self {
        let _ = self.local;
        match self.absent {}
    }
}

impl NsScroller {
    /// The value as a `AppKit.NSControl`, a class it descends from.
    #[cfg_attr(rydshift, rydshift_tool::apple(upcast))]
    pub fn as_ns_control(&self) -> NsControl {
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

    /// The value, where `object` is a `AppKit.NSScroller`.
    #[cfg_attr(rydshift, rydshift_tool::apple(downcast))]
    pub fn downcast(object: &NsObject) -> Option<NsScroller> {
        let _ = object;
        None
    }

    /// Whether `other` is the same object.
    #[cfg_attr(rydshift, rydshift_tool::apple(identical))]
    pub fn identical(&self, other: &NsScroller) -> bool {
        let _ = other;
        match self.absent {}
    }
}

impl NsScroller {
    /// `AppKit.NSScroller.isCompatibleWithOverlayScrollers`.
    #[cfg_attr(
        rydshift,
        rydshift_tool::apple(static_property = "isCompatibleWithOverlayScrollers")
    )]
    pub fn is_compatible_with_overlay_scrollers(main: MainThread) -> bool {
        main.never()
    }

    /// `AppKit.NSScroller.preferredScrollerStyle`.
    #[cfg_attr(
        rydshift,
        rydshift_tool::apple(static_property = "preferredScrollerStyle")
    )]
    pub fn preferred_scroller_style(main: MainThread) -> NsScrollerStyle {
        main.never()
    }

    /// `AppKit.NSScroller.scrollerStyle`.
    #[cfg_attr(rydshift, rydshift_tool::apple(property = "scrollerStyle"))]
    pub fn scroller_style(&self) -> NsScrollerStyle {
        match self.absent {}
    }

    /// Sets `AppKit.NSScroller.scrollerStyle`.
    #[cfg_attr(rydshift, rydshift_tool::apple(property = "scrollerStyle", set))]
    pub fn set_scroller_style(&self, value: NsScrollerStyle) {
        let _ = value;
        match self.absent {}
    }

    /// `AppKit.NSScroller.knobStyle`.
    #[cfg_attr(rydshift, rydshift_tool::apple(property = "knobStyle"))]
    pub fn knob_style(&self) -> NsScrollerKnobStyle {
        match self.absent {}
    }

    /// Sets `AppKit.NSScroller.knobStyle`.
    #[cfg_attr(rydshift, rydshift_tool::apple(property = "knobStyle", set))]
    pub fn set_knob_style(&self, value: NsScrollerKnobStyle) {
        let _ = value;
        match self.absent {}
    }

    /// `AppKit.NSScroller.rect(for:)`.
    #[cfg_attr(rydshift, rydshift_tool::apple(method = "rect(for:)"))]
    pub fn rect(&self, part_code: NsScrollerPart) -> CgRect {
        let _ = part_code;
        match self.absent {}
    }

    /// `AppKit.NSScroller.checkSpaceForParts()`.
    #[cfg_attr(rydshift, rydshift_tool::apple(method = "checkSpaceForParts()"))]
    pub fn check_space_for_parts(&self) {
        match self.absent {}
    }

    /// `AppKit.NSScroller.usableParts`.
    #[cfg_attr(rydshift, rydshift_tool::apple(property = "usableParts"))]
    pub fn usable_parts(&self) -> NsScrollerUsableParts {
        match self.absent {}
    }

    /// `AppKit.NSScroller.drawKnob()`.
    #[cfg_attr(rydshift, rydshift_tool::apple(method = "drawKnob()"))]
    pub fn draw_knob(&self) {
        match self.absent {}
    }
}

impl NsScroller {
    /// `AppKit.NSScroller.drawKnobSlot(in:highlight:)`.
    #[cfg_attr(rydshift, rydshift_tool::apple(method = "drawKnobSlot(in:highlight:)"))]
    pub fn draw_knob_slot(&self, slot_rect: CgRect, flag: bool) {
        let _ = (slot_rect, flag);
        match self.absent {}
    }

    /// `AppKit.NSScroller.testPart(_:)`.
    #[cfg_attr(rydshift, rydshift_tool::apple(method = "testPart(_:)"))]
    pub fn test_part(&self, point: CgPoint) -> NsScrollerPart {
        let _ = point;
        match self.absent {}
    }

    /// `AppKit.NSScroller.trackKnob(with:)`.
    #[cfg_attr(rydshift, rydshift_tool::apple(method = "trackKnob(with:)"))]
    pub fn track_knob(&self, event: &NsEvent) {
        let _ = event;
        match self.absent {}
    }

    /// `AppKit.NSScroller.hitPart`.
    #[cfg_attr(rydshift, rydshift_tool::apple(property = "hitPart"))]
    pub fn hit_part(&self) -> NsScrollerPart {
        match self.absent {}
    }

    /// `AppKit.NSScroller.knobProportion`.
    #[cfg_attr(rydshift, rydshift_tool::apple(property = "knobProportion"))]
    pub fn knob_proportion(&self) -> f64 {
        match self.absent {}
    }

    /// Sets `AppKit.NSScroller.knobProportion`.
    #[cfg_attr(rydshift, rydshift_tool::apple(property = "knobProportion", set))]
    pub fn set_knob_proportion(&self, value: f64) {
        let _ = value;
        match self.absent {}
    }

    /// `AppKit.NSScroller.preferredScrollerStyleDidChangeNotification`.
    #[cfg_attr(
        rydshift,
        rydshift_tool::apple(static_property = "preferredScrollerStyleDidChangeNotification")
    )]
    pub fn preferred_scroller_style_did_change_notification(
        main: MainThread,
    ) -> NsNotificationName {
        main.never()
    }

    /// `AppKit.NSScroller.init(frame:)`.
    #[cfg_attr(rydshift, rydshift_tool::apple(init = "init(frame:)"))]
    pub fn with_frame(main: MainThread, frame_rect: CgRect) -> NsScroller {
        let _ = frame_rect;
        main.never()
    }

    /// `AppKit.NSScroller.init(coder:)`.
    #[cfg_attr(rydshift, rydshift_tool::apple(init = "init(coder:)"))]
    pub fn with_coder(main: MainThread, coder: &NsCoder) -> Option<NsScroller> {
        let _ = coder;
        main.never()
    }

    /// `AppKit.NSScroller.init()`.
    #[cfg_attr(rydshift, rydshift_tool::apple(init = "init()"))]
    pub fn new(main: MainThread) -> NsScroller {
        main.never()
    }
}

/// `AppKit.NSScroller.KnobStyle`.
#[cfg_attr(rydshift, rydshift_tool::apple(cases = "AppKit.NSScroller.KnobStyle"))]
#[derive(Clone, Copy, PartialEq, Eq, Hash, Debug)]
pub enum NsScrollerKnobStyle {
    #[cfg_attr(rydshift, rydshift_tool::apple(case = "default"))]
    Default,
    #[cfg_attr(rydshift, rydshift_tool::apple(case = "dark"))]
    Dark,
    #[cfg_attr(rydshift, rydshift_tool::apple(case = "light"))]
    Light,
}
