// AppKit, the Mac's interface.
//
// Written by `tooling/apple/` from the symbol graphs of Xcode build 17F42's SDKs:
// `pixi run generate:apple` writes it again; never edit it.

/// `AppKit.NSSlider`.
#[cfg_attr(rydshift, rydshift_tool::apple(class = "AppKit.NSSlider", main_actor))]
pub struct NsSlider {
    pub(crate) absent: Absent,
    /// Keeps the value on the main thread, which made it.
    local: PhantomData<*const ()>,
}

impl Clone for NsSlider {
    #[cfg_attr(rydshift, rydshift_tool::apple(identity))]
    fn clone(&self) -> Self {
        let _ = self.local;
        match self.absent {}
    }
}

impl NsSlider {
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

    /// The value, where `object` is a `AppKit.NSSlider`.
    #[cfg_attr(rydshift, rydshift_tool::apple(downcast))]
    pub fn downcast(object: &NsObject) -> Option<NsSlider> {
        let _ = object;
        None
    }

    /// Whether `other` is the same object.
    #[cfg_attr(rydshift, rydshift_tool::apple(identical))]
    pub fn identical(&self, other: &NsSlider) -> bool {
        let _ = other;
        match self.absent {}
    }
}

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
