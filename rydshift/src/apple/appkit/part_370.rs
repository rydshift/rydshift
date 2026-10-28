// AppKit, the Mac's interface.
//
// Written by `tooling/apple/` from the symbol graphs of Xcode build 17F42's SDKs:
// `pixi run generate:apple` writes it again; never edit it.

impl NsSlider {
    /// `AppKit.NSSlider.sliderType`.
    #[cfg_attr(rydshift, rydshift_tool::apple(property = "sliderType"))]
    pub fn slider_type(&self) -> NsSliderSliderType {
        match self.absent {}
    }

    /// Sets `AppKit.NSSlider.sliderType`.
    #[cfg_attr(rydshift, rydshift_tool::apple(property = "sliderType", set))]
    pub fn set_slider_type(&self, value: NsSliderSliderType) {
        let _ = value;
        match self.absent {}
    }

    /// `AppKit.NSSlider.minValue`.
    #[cfg_attr(rydshift, rydshift_tool::apple(property = "minValue"))]
    pub fn min_value(&self) -> f64 {
        match self.absent {}
    }

    /// Sets `AppKit.NSSlider.minValue`.
    #[cfg_attr(rydshift, rydshift_tool::apple(property = "minValue", set))]
    pub fn set_min_value(&self, value: f64) {
        let _ = value;
        match self.absent {}
    }

    /// `AppKit.NSSlider.maxValue`.
    #[cfg_attr(rydshift, rydshift_tool::apple(property = "maxValue"))]
    pub fn max_value(&self) -> f64 {
        match self.absent {}
    }

    /// Sets `AppKit.NSSlider.maxValue`.
    #[cfg_attr(rydshift, rydshift_tool::apple(property = "maxValue", set))]
    pub fn set_max_value(&self, value: f64) {
        let _ = value;
        match self.absent {}
    }

    /// `AppKit.NSSlider.neutralValue`.
    #[cfg_attr(
        rydshift,
        rydshift_tool::apple(property = "neutralValue", available = "macOS 26.0")
    )]
    pub fn neutral_value(&self, since: SinceMacos26_0) -> f64 {
        let _ = since;
        match self.absent {}
    }

    /// Sets `AppKit.NSSlider.neutralValue`.
    #[cfg_attr(
        rydshift,
        rydshift_tool::apple(property = "neutralValue", set, available = "macOS 26.0")
    )]
    pub fn set_neutral_value(&self, since: SinceMacos26_0, value: f64) {
        let _ = (since, value);
        match self.absent {}
    }

    /// `AppKit.NSSlider.altIncrementValue`.
    #[cfg_attr(rydshift, rydshift_tool::apple(property = "altIncrementValue"))]
    pub fn alt_increment_value(&self) -> f64 {
        match self.absent {}
    }

    /// Sets `AppKit.NSSlider.altIncrementValue`.
    #[cfg_attr(rydshift, rydshift_tool::apple(property = "altIncrementValue", set))]
    pub fn set_alt_increment_value(&self, value: f64) {
        let _ = value;
        match self.absent {}
    }
}

impl NsSlider {
    /// `AppKit.NSSlider.knobThickness`.
    #[cfg_attr(rydshift, rydshift_tool::apple(property = "knobThickness"))]
    pub fn knob_thickness(&self) -> f64 {
        match self.absent {}
    }

    /// `AppKit.NSSlider.acceptsFirstMouse(for:)`.
    #[cfg_attr(rydshift, rydshift_tool::apple(method = "acceptsFirstMouse(for:)"))]
    pub fn accepts_first_mouse(&self, event: Option<&NsEvent>) -> bool {
        let _ = event;
        match self.absent {}
    }

    /// `AppKit.NSSlider.isVertical`.
    #[cfg_attr(rydshift, rydshift_tool::apple(property = "isVertical"))]
    pub fn is_vertical(&self) -> bool {
        match self.absent {}
    }

    /// Sets `AppKit.NSSlider.isVertical`.
    #[cfg_attr(rydshift, rydshift_tool::apple(property = "isVertical", set))]
    pub fn set_is_vertical(&self, value: bool) {
        let _ = value;
        match self.absent {}
    }

    /// `AppKit.NSSlider.trackFillColor`.
    #[cfg_attr(rydshift, rydshift_tool::apple(property = "trackFillColor"))]
    pub fn track_fill_color(&self) -> Option<NsColor> {
        match self.absent {}
    }

    /// Sets `AppKit.NSSlider.trackFillColor`.
    #[cfg_attr(rydshift, rydshift_tool::apple(property = "trackFillColor", set))]
    pub fn set_track_fill_color(&self, value: Option<&NsColor>) {
        let _ = value;
        match self.absent {}
    }

    /// `AppKit.NSSlider.numberOfTickMarks`.
    #[cfg_attr(rydshift, rydshift_tool::apple(property = "numberOfTickMarks"))]
    pub fn number_of_tick_marks(&self) -> isize {
        match self.absent {}
    }

    /// Sets `AppKit.NSSlider.numberOfTickMarks`.
    #[cfg_attr(rydshift, rydshift_tool::apple(property = "numberOfTickMarks", set))]
    pub fn set_number_of_tick_marks(&self, value: isize) {
        let _ = value;
        match self.absent {}
    }

    /// `AppKit.NSSlider.tickMarkPosition`.
    #[cfg_attr(rydshift, rydshift_tool::apple(property = "tickMarkPosition"))]
    pub fn tick_mark_position(&self) -> NsSliderTickMarkPosition {
        match self.absent {}
    }

    /// Sets `AppKit.NSSlider.tickMarkPosition`.
    #[cfg_attr(rydshift, rydshift_tool::apple(property = "tickMarkPosition", set))]
    pub fn set_tick_mark_position(&self, value: NsSliderTickMarkPosition) {
        let _ = value;
        match self.absent {}
    }
}

impl NsSlider {
    /// `AppKit.NSSlider.allowsTickMarkValuesOnly`.
    #[cfg_attr(rydshift, rydshift_tool::apple(property = "allowsTickMarkValuesOnly"))]
    pub fn allows_tick_mark_values_only(&self) -> bool {
        match self.absent {}
    }

    /// Sets `AppKit.NSSlider.allowsTickMarkValuesOnly`.
    #[cfg_attr(
        rydshift,
        rydshift_tool::apple(property = "allowsTickMarkValuesOnly", set)
    )]
    pub fn set_allows_tick_mark_values_only(&self, value: bool) {
        let _ = value;
        match self.absent {}
    }

    /// `AppKit.NSSlider.tickMarkValue(at:)`.
    #[cfg_attr(rydshift, rydshift_tool::apple(method = "tickMarkValue(at:)"))]
    pub fn tick_mark_value(&self, index: isize) -> f64 {
        let _ = index;
        match self.absent {}
    }

    /// `AppKit.NSSlider.rectOfTickMark(at:)`.
    #[cfg_attr(rydshift, rydshift_tool::apple(method = "rectOfTickMark(at:)"))]
    pub fn rect_of_tick_mark(&self, index: isize) -> CgRect {
        let _ = index;
        match self.absent {}
    }

    /// `AppKit.NSSlider.indexOfTickMark(at:)`.
    #[cfg_attr(rydshift, rydshift_tool::apple(method = "indexOfTickMark(at:)"))]
    pub fn index_of_tick_mark(&self, point: CgPoint) -> isize {
        let _ = point;
        match self.absent {}
    }

    /// `AppKit.NSSlider.closestTickMarkValue(toValue:)`.
    #[cfg_attr(
        rydshift,
        rydshift_tool::apple(method = "closestTickMarkValue(toValue:)")
    )]
    pub fn closest_tick_mark_value(&self, value: f64) -> f64 {
        let _ = value;
        match self.absent {}
    }

    /// `AppKit.NSSlider.init(frame:)`.
    #[cfg_attr(rydshift, rydshift_tool::apple(init = "init(frame:)"))]
    pub fn with_frame(main: MainThread, frame_rect: CgRect) -> NsSlider {
        let _ = frame_rect;
        main.never()
    }

    /// `AppKit.NSSlider.init(coder:)`.
    #[cfg_attr(rydshift, rydshift_tool::apple(init = "init(coder:)"))]
    pub fn with_coder(main: MainThread, coder: &NsCoder) -> Option<NsSlider> {
        let _ = coder;
        main.never()
    }

    /// `AppKit.NSSlider.init()`.
    #[cfg_attr(rydshift, rydshift_tool::apple(init = "init()"))]
    pub fn new(main: MainThread) -> NsSlider {
        main.never()
    }

    /// `AppKit.NSSlider.accessibilityLabel()`.
    #[cfg_attr(rydshift, rydshift_tool::apple(method = "accessibilityLabel()"))]
    pub fn accessibility_label(&self) -> Option<String> {
        match self.absent {}
    }
}
