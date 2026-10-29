// AppKit, the Mac's interface.
//
// Written by `tooling/apple/` from the symbol graphs of Xcode build 17F42's SDKs:
// `pixi run generate:apple` writes it again; never edit it.

impl NsScroller {
    /// `AppKit.NSScroller.isCompatibleWithOverlayScrollers`.
    #[cfg_attr(
        rydshift,
        rydshift_tool::apple(static_property = "isCompatibleWithOverlayScrollers")
    )]
    pub fn is_compatible_with_overlay_scrollers(main: MainThread) -> bool {
        main.never()
    }

    /// `AppKit.NSScroller.scrollerWidth(for:scrollerStyle:)`.
    #[cfg_attr(
        rydshift,
        rydshift_tool::apple(static_method = "scrollerWidth(for:scrollerStyle:)")
    )]
    pub fn scroller_width(
        main: MainThread,
        control_size: NsControlControlSize,
        scroller_style: NsScrollerStyle,
    ) -> f64 {
        let _ = (control_size, scroller_style);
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
}

impl NsScroller {
    /// `AppKit.NSScroller.controlSize`.
    #[cfg_attr(rydshift, rydshift_tool::apple(property = "controlSize"))]
    pub fn control_size(&self) -> NsControlControlSize {
        match self.absent {}
    }

    /// Sets `AppKit.NSScroller.controlSize`.
    #[cfg_attr(rydshift, rydshift_tool::apple(property = "controlSize", set))]
    pub fn set_control_size(&self, value: NsControlControlSize) {
        let _ = value;
        match self.absent {}
    }

    /// `AppKit.NSScroller.drawKnob()`.
    #[cfg_attr(rydshift, rydshift_tool::apple(method = "drawKnob()"))]
    pub fn draw_knob(&self) {
        match self.absent {}
    }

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
}

impl NsScroller {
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
#[cfg_attr(rydshift, rydshift_tool::apple(raw = "AppKit.NSScroller.KnobStyle"))]
#[derive(Clone, Copy, PartialEq, Eq, Hash, Debug)]
pub struct NsScrollerKnobStyle(pub isize);

impl NsScrollerKnobStyle {
    /// `AppKit.NSScroller.KnobStyle.default`.
    pub const DEFAULT: NsScrollerKnobStyle = NsScrollerKnobStyle(0);

    /// `AppKit.NSScroller.KnobStyle.dark`.
    pub const DARK: NsScrollerKnobStyle = NsScrollerKnobStyle(1);

    /// `AppKit.NSScroller.KnobStyle.light`.
    pub const LIGHT: NsScrollerKnobStyle = NsScrollerKnobStyle(2);
}

/// `AppKit.NSScroller.Part`.
#[cfg_attr(rydshift, rydshift_tool::apple(raw = "AppKit.NSScroller.Part"))]
#[derive(Clone, Copy, PartialEq, Eq, Hash, Debug)]
pub struct NsScrollerPart(pub usize);

impl NsScrollerPart {
    /// `AppKit.NSScroller.Part.noPart`.
    pub const NO_PART: NsScrollerPart = NsScrollerPart(0);

    /// `AppKit.NSScroller.Part.decrementPage`.
    pub const DECREMENT_PAGE: NsScrollerPart = NsScrollerPart(1);

    /// `AppKit.NSScroller.Part.knob`.
    pub const KNOB: NsScrollerPart = NsScrollerPart(2);

    /// `AppKit.NSScroller.Part.incrementPage`.
    pub const INCREMENT_PAGE: NsScrollerPart = NsScrollerPart(3);

    /// `AppKit.NSScroller.Part.knobSlot`.
    pub const KNOB_SLOT: NsScrollerPart = NsScrollerPart(6);
}

/// `AppKit.NSScroller.Style`.
#[cfg_attr(rydshift, rydshift_tool::apple(raw = "AppKit.NSScroller.Style"))]
#[derive(Clone, Copy, PartialEq, Eq, Hash, Debug)]
pub struct NsScrollerStyle(pub isize);
