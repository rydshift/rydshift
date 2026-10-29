// AppKit, the Mac's interface.
//
// Written by `tooling/apple/` from the symbol graphs of Xcode build 17F42's SDKs:
// `pixi run generate:apple` writes it again; never edit it.

impl NsSliderCell {
    /// `AppKit.NSSliderCell.prefersTrackingUntilMouseUp`.
    #[cfg_attr(
        rydshift,
        rydshift_tool::apple(static_property = "prefersTrackingUntilMouseUp")
    )]
    pub fn prefers_tracking_until_mouse_up(main: MainThread) -> bool {
        main.never()
    }

    /// `AppKit.NSSliderCell.minValue`.
    #[cfg_attr(rydshift, rydshift_tool::apple(property = "minValue"))]
    pub fn min_value(&self) -> f64 {
        match self.absent {}
    }

    /// Sets `AppKit.NSSliderCell.minValue`.
    #[cfg_attr(rydshift, rydshift_tool::apple(property = "minValue", set))]
    pub fn set_min_value(&self, value: f64) {
        let _ = value;
        match self.absent {}
    }

    /// `AppKit.NSSliderCell.maxValue`.
    #[cfg_attr(rydshift, rydshift_tool::apple(property = "maxValue"))]
    pub fn max_value(&self) -> f64 {
        match self.absent {}
    }

    /// Sets `AppKit.NSSliderCell.maxValue`.
    #[cfg_attr(rydshift, rydshift_tool::apple(property = "maxValue", set))]
    pub fn set_max_value(&self, value: f64) {
        let _ = value;
        match self.absent {}
    }

    /// `AppKit.NSSliderCell.altIncrementValue`.
    #[cfg_attr(rydshift, rydshift_tool::apple(property = "altIncrementValue"))]
    pub fn alt_increment_value(&self) -> f64 {
        match self.absent {}
    }

    /// Sets `AppKit.NSSliderCell.altIncrementValue`.
    #[cfg_attr(rydshift, rydshift_tool::apple(property = "altIncrementValue", set))]
    pub fn set_alt_increment_value(&self, value: f64) {
        let _ = value;
        match self.absent {}
    }

    /// `AppKit.NSSliderCell.sliderType`.
    #[cfg_attr(rydshift, rydshift_tool::apple(property = "sliderType"))]
    pub fn slider_type(&self) -> NsSliderSliderType {
        match self.absent {}
    }

    /// Sets `AppKit.NSSliderCell.sliderType`.
    #[cfg_attr(rydshift, rydshift_tool::apple(property = "sliderType", set))]
    pub fn set_slider_type(&self, value: NsSliderSliderType) {
        let _ = value;
        match self.absent {}
    }

    /// `AppKit.NSSliderCell.isVertical`.
    #[cfg_attr(rydshift, rydshift_tool::apple(property = "isVertical"))]
    pub fn is_vertical(&self) -> bool {
        match self.absent {}
    }
}

impl NsSliderCell {
    /// Sets `AppKit.NSSliderCell.isVertical`.
    #[cfg_attr(rydshift, rydshift_tool::apple(property = "isVertical", set))]
    pub fn set_is_vertical(&self, value: bool) {
        let _ = value;
        match self.absent {}
    }

    /// `AppKit.NSSliderCell.trackRect`.
    #[cfg_attr(rydshift, rydshift_tool::apple(property = "trackRect"))]
    pub fn track_rect(&self) -> CgRect {
        match self.absent {}
    }

    /// `AppKit.NSSliderCell.knobThickness`.
    #[cfg_attr(rydshift, rydshift_tool::apple(property = "knobThickness"))]
    pub fn knob_thickness(&self) -> f64 {
        match self.absent {}
    }

    /// `AppKit.NSSliderCell.knobRect(flipped:)`.
    #[cfg_attr(rydshift, rydshift_tool::apple(method = "knobRect(flipped:)"))]
    pub fn knob_rect(&self, flipped: bool) -> CgRect {
        let _ = flipped;
        match self.absent {}
    }

    /// `AppKit.NSSliderCell.barRect(flipped:)`.
    #[cfg_attr(rydshift, rydshift_tool::apple(method = "barRect(flipped:)"))]
    pub fn bar_rect(&self, flipped: bool) -> CgRect {
        let _ = flipped;
        match self.absent {}
    }

    /// `AppKit.NSSliderCell.drawKnob(_:)`.
    #[cfg_attr(rydshift, rydshift_tool::apple(method = "drawKnob(_:)"))]
    pub fn draw_knob_cg_rect(&self, knob_rect: CgRect) {
        let _ = knob_rect;
        match self.absent {}
    }

    /// `AppKit.NSSliderCell.drawKnob()`.
    #[cfg_attr(rydshift, rydshift_tool::apple(method = "drawKnob()"))]
    pub fn draw_knob(&self) {
        match self.absent {}
    }

    /// `AppKit.NSSliderCell.drawBar(inside:flipped:)`.
    #[cfg_attr(rydshift, rydshift_tool::apple(method = "drawBar(inside:flipped:)"))]
    pub fn draw_bar(&self, rect: CgRect, flipped: bool) {
        let _ = (rect, flipped);
        match self.absent {}
    }

    /// `AppKit.NSSliderCell.numberOfTickMarks`.
    #[cfg_attr(rydshift, rydshift_tool::apple(property = "numberOfTickMarks"))]
    pub fn number_of_tick_marks(&self) -> isize {
        match self.absent {}
    }

    /// Sets `AppKit.NSSliderCell.numberOfTickMarks`.
    #[cfg_attr(rydshift, rydshift_tool::apple(property = "numberOfTickMarks", set))]
    pub fn set_number_of_tick_marks(&self, value: isize) {
        let _ = value;
        match self.absent {}
    }
}

impl NsSliderCell {
    /// `AppKit.NSSliderCell.tickMarkPosition`.
    #[cfg_attr(rydshift, rydshift_tool::apple(property = "tickMarkPosition"))]
    pub fn tick_mark_position(&self) -> NsSliderTickMarkPosition {
        match self.absent {}
    }

    /// Sets `AppKit.NSSliderCell.tickMarkPosition`.
    #[cfg_attr(rydshift, rydshift_tool::apple(property = "tickMarkPosition", set))]
    pub fn set_tick_mark_position(&self, value: NsSliderTickMarkPosition) {
        let _ = value;
        match self.absent {}
    }

    /// `AppKit.NSSliderCell.allowsTickMarkValuesOnly`.
    #[cfg_attr(rydshift, rydshift_tool::apple(property = "allowsTickMarkValuesOnly"))]
    pub fn allows_tick_mark_values_only(&self) -> bool {
        match self.absent {}
    }

    /// Sets `AppKit.NSSliderCell.allowsTickMarkValuesOnly`.
    #[cfg_attr(
        rydshift,
        rydshift_tool::apple(property = "allowsTickMarkValuesOnly", set)
    )]
    pub fn set_allows_tick_mark_values_only(&self, value: bool) {
        let _ = value;
        match self.absent {}
    }

    /// `AppKit.NSSliderCell.tickMarkValue(at:)`.
    #[cfg_attr(rydshift, rydshift_tool::apple(method = "tickMarkValue(at:)"))]
    pub fn tick_mark_value(&self, index: isize) -> f64 {
        let _ = index;
        match self.absent {}
    }

    /// `AppKit.NSSliderCell.rectOfTickMark(at:)`.
    #[cfg_attr(rydshift, rydshift_tool::apple(method = "rectOfTickMark(at:)"))]
    pub fn rect_of_tick_mark(&self, index: isize) -> CgRect {
        let _ = index;
        match self.absent {}
    }

    /// `AppKit.NSSliderCell.indexOfTickMark(at:)`.
    #[cfg_attr(rydshift, rydshift_tool::apple(method = "indexOfTickMark(at:)"))]
    pub fn index_of_tick_mark(&self, point: CgPoint) -> isize {
        let _ = point;
        match self.absent {}
    }

    /// `AppKit.NSSliderCell.closestTickMarkValue(toValue:)`.
    #[cfg_attr(
        rydshift,
        rydshift_tool::apple(method = "closestTickMarkValue(toValue:)")
    )]
    pub fn closest_tick_mark_value(&self, value: f64) -> f64 {
        let _ = value;
        match self.absent {}
    }

    /// `AppKit.NSSliderCell.drawTickMarks()`.
    #[cfg_attr(rydshift, rydshift_tool::apple(method = "drawTickMarks()"))]
    pub fn draw_tick_marks(&self) {
        match self.absent {}
    }

    /// `AppKit.NSSliderCell.init()`.
    #[cfg_attr(rydshift, rydshift_tool::apple(init = "init()"))]
    pub fn new(main: MainThread) -> NsSliderCell {
        main.never()
    }
}
