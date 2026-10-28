// AppKit, the Mac's interface.
//
// Written by `tooling/apple/` from the symbol graphs of Xcode build 17F42's SDKs:
// `pixi run generate:apple` writes it again; never edit it.

impl NsLevelIndicator {
    /// `AppKit.NSLevelIndicator.criticalValue`.
    #[cfg_attr(rydshift, rydshift_tool::apple(property = "criticalValue"))]
    pub fn critical_value(&self) -> f64 {
        match self.absent {}
    }

    /// Sets `AppKit.NSLevelIndicator.criticalValue`.
    #[cfg_attr(rydshift, rydshift_tool::apple(property = "criticalValue", set))]
    pub fn set_critical_value(&self, value: f64) {
        let _ = value;
        match self.absent {}
    }

    /// `AppKit.NSLevelIndicator.tickMarkPosition`.
    #[cfg_attr(rydshift, rydshift_tool::apple(property = "tickMarkPosition"))]
    pub fn tick_mark_position(&self) -> NsSliderTickMarkPosition {
        match self.absent {}
    }

    /// Sets `AppKit.NSLevelIndicator.tickMarkPosition`.
    #[cfg_attr(rydshift, rydshift_tool::apple(property = "tickMarkPosition", set))]
    pub fn set_tick_mark_position(&self, value: NsSliderTickMarkPosition) {
        let _ = value;
        match self.absent {}
    }

    /// `AppKit.NSLevelIndicator.numberOfTickMarks`.
    #[cfg_attr(rydshift, rydshift_tool::apple(property = "numberOfTickMarks"))]
    pub fn number_of_tick_marks(&self) -> isize {
        match self.absent {}
    }

    /// Sets `AppKit.NSLevelIndicator.numberOfTickMarks`.
    #[cfg_attr(rydshift, rydshift_tool::apple(property = "numberOfTickMarks", set))]
    pub fn set_number_of_tick_marks(&self, value: isize) {
        let _ = value;
        match self.absent {}
    }

    /// `AppKit.NSLevelIndicator.numberOfMajorTickMarks`.
    #[cfg_attr(rydshift, rydshift_tool::apple(property = "numberOfMajorTickMarks"))]
    pub fn number_of_major_tick_marks(&self) -> isize {
        match self.absent {}
    }

    /// Sets `AppKit.NSLevelIndicator.numberOfMajorTickMarks`.
    #[cfg_attr(
        rydshift,
        rydshift_tool::apple(property = "numberOfMajorTickMarks", set)
    )]
    pub fn set_number_of_major_tick_marks(&self, value: isize) {
        let _ = value;
        match self.absent {}
    }

    /// `AppKit.NSLevelIndicator.tickMarkValue(at:)`.
    #[cfg_attr(rydshift, rydshift_tool::apple(method = "tickMarkValue(at:)"))]
    pub fn tick_mark_value(&self, index: isize) -> f64 {
        let _ = index;
        match self.absent {}
    }

    /// `AppKit.NSLevelIndicator.rectOfTickMark(at:)`.
    #[cfg_attr(rydshift, rydshift_tool::apple(method = "rectOfTickMark(at:)"))]
    pub fn rect_of_tick_mark(&self, index: isize) -> CgRect {
        let _ = index;
        match self.absent {}
    }
}

impl NsLevelIndicator {
    /// `AppKit.NSLevelIndicator.fillColor`.
    #[cfg_attr(rydshift, rydshift_tool::apple(property = "fillColor"))]
    pub fn fill_color(&self) -> Option<NsColor> {
        match self.absent {}
    }

    /// Sets `AppKit.NSLevelIndicator.fillColor`.
    #[cfg_attr(rydshift, rydshift_tool::apple(property = "fillColor", set))]
    pub fn set_fill_color(&self, value: Option<&NsColor>) {
        let _ = value;
        match self.absent {}
    }

    /// `AppKit.NSLevelIndicator.warningFillColor`.
    #[cfg_attr(rydshift, rydshift_tool::apple(property = "warningFillColor"))]
    pub fn warning_fill_color(&self) -> Option<NsColor> {
        match self.absent {}
    }

    /// Sets `AppKit.NSLevelIndicator.warningFillColor`.
    #[cfg_attr(rydshift, rydshift_tool::apple(property = "warningFillColor", set))]
    pub fn set_warning_fill_color(&self, value: Option<&NsColor>) {
        let _ = value;
        match self.absent {}
    }

    /// `AppKit.NSLevelIndicator.criticalFillColor`.
    #[cfg_attr(rydshift, rydshift_tool::apple(property = "criticalFillColor"))]
    pub fn critical_fill_color(&self) -> Option<NsColor> {
        match self.absent {}
    }

    /// Sets `AppKit.NSLevelIndicator.criticalFillColor`.
    #[cfg_attr(rydshift, rydshift_tool::apple(property = "criticalFillColor", set))]
    pub fn set_critical_fill_color(&self, value: Option<&NsColor>) {
        let _ = value;
        match self.absent {}
    }

    /// `AppKit.NSLevelIndicator.drawsTieredCapacityLevels`.
    #[cfg_attr(rydshift, rydshift_tool::apple(property = "drawsTieredCapacityLevels"))]
    pub fn draws_tiered_capacity_levels(&self) -> bool {
        match self.absent {}
    }

    /// Sets `AppKit.NSLevelIndicator.drawsTieredCapacityLevels`.
    #[cfg_attr(
        rydshift,
        rydshift_tool::apple(property = "drawsTieredCapacityLevels", set)
    )]
    pub fn set_draws_tiered_capacity_levels(&self, value: bool) {
        let _ = value;
        match self.absent {}
    }

    /// `AppKit.NSLevelIndicator.placeholderVisibility`.
    #[cfg_attr(rydshift, rydshift_tool::apple(property = "placeholderVisibility"))]
    pub fn placeholder_visibility(&self) -> NsLevelIndicatorPlaceholderVisibility {
        match self.absent {}
    }

    /// Sets `AppKit.NSLevelIndicator.placeholderVisibility`.
    #[cfg_attr(
        rydshift,
        rydshift_tool::apple(property = "placeholderVisibility", set)
    )]
    pub fn set_placeholder_visibility(&self, value: NsLevelIndicatorPlaceholderVisibility) {
        let _ = value;
        match self.absent {}
    }
}

impl NsLevelIndicator {
    /// `AppKit.NSLevelIndicator.ratingImage`.
    #[cfg_attr(rydshift, rydshift_tool::apple(property = "ratingImage"))]
    pub fn rating_image(&self) -> Option<NsImage> {
        match self.absent {}
    }

    /// Sets `AppKit.NSLevelIndicator.ratingImage`.
    #[cfg_attr(rydshift, rydshift_tool::apple(property = "ratingImage", set))]
    pub fn set_rating_image(&self, value: Option<&NsImage>) {
        let _ = value;
        match self.absent {}
    }

    /// `AppKit.NSLevelIndicator.ratingPlaceholderImage`.
    #[cfg_attr(rydshift, rydshift_tool::apple(property = "ratingPlaceholderImage"))]
    pub fn rating_placeholder_image(&self) -> Option<NsImage> {
        match self.absent {}
    }

    /// Sets `AppKit.NSLevelIndicator.ratingPlaceholderImage`.
    #[cfg_attr(
        rydshift,
        rydshift_tool::apple(property = "ratingPlaceholderImage", set)
    )]
    pub fn set_rating_placeholder_image(&self, value: Option<&NsImage>) {
        let _ = value;
        match self.absent {}
    }

    /// `AppKit.NSLevelIndicator.init(frame:)`.
    #[cfg_attr(rydshift, rydshift_tool::apple(init = "init(frame:)"))]
    pub fn with_frame(main: MainThread, frame_rect: CgRect) -> NsLevelIndicator {
        let _ = frame_rect;
        main.never()
    }

    /// `AppKit.NSLevelIndicator.init(coder:)`.
    #[cfg_attr(rydshift, rydshift_tool::apple(init = "init(coder:)"))]
    pub fn with_coder(main: MainThread, coder: &NsCoder) -> Option<NsLevelIndicator> {
        let _ = coder;
        main.never()
    }

    /// `AppKit.NSLevelIndicator.init()`.
    #[cfg_attr(rydshift, rydshift_tool::apple(init = "init()"))]
    pub fn new(main: MainThread) -> NsLevelIndicator {
        main.never()
    }
}
