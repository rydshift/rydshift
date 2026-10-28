// AppKit, the Mac's interface.
//
// Written by `tooling/apple/` from the symbol graphs of Xcode build 17F42's SDKs:
// `pixi run generate:apple` writes it again; never edit it.

/// `AppKit.NSLevelIndicatorCell`.
#[cfg_attr(
    rydshift,
    rydshift_tool::apple(class = "AppKit.NSLevelIndicatorCell", main_actor)
)]
pub struct NsLevelIndicatorCell {
    pub(crate) absent: Absent,
    /// Keeps the value on the main thread, which made it.
    local: PhantomData<*const ()>,
}

impl Clone for NsLevelIndicatorCell {
    #[cfg_attr(rydshift, rydshift_tool::apple(identity))]
    fn clone(&self) -> Self {
        let _ = self.local;
        match self.absent {}
    }
}

impl NsLevelIndicatorCell {
    /// The value as a `AppKit.NSActionCell`, a class it descends from.
    #[cfg_attr(rydshift, rydshift_tool::apple(upcast))]
    pub fn as_ns_action_cell(&self) -> NsActionCell {
        match self.absent {}
    }

    /// The value as a `AppKit.NSCell`, a class it descends from.
    #[cfg_attr(rydshift, rydshift_tool::apple(upcast))]
    pub fn as_ns_cell(&self) -> NsCell {
        match self.absent {}
    }

    /// The value as a `ObjectiveC.NSObject`, a class it descends from.
    #[cfg_attr(rydshift, rydshift_tool::apple(upcast))]
    pub fn as_ns_object(&self) -> NsObject {
        match self.absent {}
    }

    /// The value, where `object` is a `AppKit.NSLevelIndicatorCell`.
    #[cfg_attr(rydshift, rydshift_tool::apple(downcast))]
    pub fn downcast(object: &NsObject) -> Option<NsLevelIndicatorCell> {
        let _ = object;
        None
    }

    /// Whether `other` is the same object.
    #[cfg_attr(rydshift, rydshift_tool::apple(identical))]
    pub fn identical(&self, other: &NsLevelIndicatorCell) -> bool {
        let _ = other;
        match self.absent {}
    }
}

impl NsLevelIndicatorCell {
    /// `AppKit.NSLevelIndicatorCell.init(levelIndicatorStyle:)`.
    #[cfg_attr(rydshift, rydshift_tool::apple(init = "init(levelIndicatorStyle:)"))]
    pub fn with_level_indicator_style(
        main: MainThread,
        level_indicator_style: NsLevelIndicatorStyle,
    ) -> NsLevelIndicatorCell {
        let _ = level_indicator_style;
        main.never()
    }

    /// `AppKit.NSLevelIndicatorCell.levelIndicatorStyle`.
    #[cfg_attr(rydshift, rydshift_tool::apple(property = "levelIndicatorStyle"))]
    pub fn level_indicator_style(&self) -> NsLevelIndicatorStyle {
        match self.absent {}
    }

    /// Sets `AppKit.NSLevelIndicatorCell.levelIndicatorStyle`.
    #[cfg_attr(rydshift, rydshift_tool::apple(property = "levelIndicatorStyle", set))]
    pub fn set_level_indicator_style(&self, value: NsLevelIndicatorStyle) {
        let _ = value;
        match self.absent {}
    }

    /// `AppKit.NSLevelIndicatorCell.minValue`.
    #[cfg_attr(rydshift, rydshift_tool::apple(property = "minValue"))]
    pub fn min_value(&self) -> f64 {
        match self.absent {}
    }

    /// Sets `AppKit.NSLevelIndicatorCell.minValue`.
    #[cfg_attr(rydshift, rydshift_tool::apple(property = "minValue", set))]
    pub fn set_min_value(&self, value: f64) {
        let _ = value;
        match self.absent {}
    }

    /// `AppKit.NSLevelIndicatorCell.maxValue`.
    #[cfg_attr(rydshift, rydshift_tool::apple(property = "maxValue"))]
    pub fn max_value(&self) -> f64 {
        match self.absent {}
    }

    /// Sets `AppKit.NSLevelIndicatorCell.maxValue`.
    #[cfg_attr(rydshift, rydshift_tool::apple(property = "maxValue", set))]
    pub fn set_max_value(&self, value: f64) {
        let _ = value;
        match self.absent {}
    }

    /// `AppKit.NSLevelIndicatorCell.warningValue`.
    #[cfg_attr(rydshift, rydshift_tool::apple(property = "warningValue"))]
    pub fn warning_value(&self) -> f64 {
        match self.absent {}
    }

    /// Sets `AppKit.NSLevelIndicatorCell.warningValue`.
    #[cfg_attr(rydshift, rydshift_tool::apple(property = "warningValue", set))]
    pub fn set_warning_value(&self, value: f64) {
        let _ = value;
        match self.absent {}
    }

    /// `AppKit.NSLevelIndicatorCell.criticalValue`.
    #[cfg_attr(rydshift, rydshift_tool::apple(property = "criticalValue"))]
    pub fn critical_value(&self) -> f64 {
        match self.absent {}
    }
}

impl NsLevelIndicatorCell {
    /// Sets `AppKit.NSLevelIndicatorCell.criticalValue`.
    #[cfg_attr(rydshift, rydshift_tool::apple(property = "criticalValue", set))]
    pub fn set_critical_value(&self, value: f64) {
        let _ = value;
        match self.absent {}
    }

    /// `AppKit.NSLevelIndicatorCell.tickMarkPosition`.
    #[cfg_attr(rydshift, rydshift_tool::apple(property = "tickMarkPosition"))]
    pub fn tick_mark_position(&self) -> NsSliderTickMarkPosition {
        match self.absent {}
    }

    /// Sets `AppKit.NSLevelIndicatorCell.tickMarkPosition`.
    #[cfg_attr(rydshift, rydshift_tool::apple(property = "tickMarkPosition", set))]
    pub fn set_tick_mark_position(&self, value: NsSliderTickMarkPosition) {
        let _ = value;
        match self.absent {}
    }

    /// `AppKit.NSLevelIndicatorCell.numberOfTickMarks`.
    #[cfg_attr(rydshift, rydshift_tool::apple(property = "numberOfTickMarks"))]
    pub fn number_of_tick_marks(&self) -> isize {
        match self.absent {}
    }

    /// Sets `AppKit.NSLevelIndicatorCell.numberOfTickMarks`.
    #[cfg_attr(rydshift, rydshift_tool::apple(property = "numberOfTickMarks", set))]
    pub fn set_number_of_tick_marks(&self, value: isize) {
        let _ = value;
        match self.absent {}
    }

    /// `AppKit.NSLevelIndicatorCell.numberOfMajorTickMarks`.
    #[cfg_attr(rydshift, rydshift_tool::apple(property = "numberOfMajorTickMarks"))]
    pub fn number_of_major_tick_marks(&self) -> isize {
        match self.absent {}
    }

    /// Sets `AppKit.NSLevelIndicatorCell.numberOfMajorTickMarks`.
    #[cfg_attr(
        rydshift,
        rydshift_tool::apple(property = "numberOfMajorTickMarks", set)
    )]
    pub fn set_number_of_major_tick_marks(&self, value: isize) {
        let _ = value;
        match self.absent {}
    }

    /// `AppKit.NSLevelIndicatorCell.rectOfTickMark(at:)`.
    #[cfg_attr(rydshift, rydshift_tool::apple(method = "rectOfTickMark(at:)"))]
    pub fn rect_of_tick_mark(&self, index: isize) -> CgRect {
        let _ = index;
        match self.absent {}
    }

    /// `AppKit.NSLevelIndicatorCell.tickMarkValue(at:)`.
    #[cfg_attr(rydshift, rydshift_tool::apple(method = "tickMarkValue(at:)"))]
    pub fn tick_mark_value(&self, index: isize) -> f64 {
        let _ = index;
        match self.absent {}
    }

    /// `AppKit.NSLevelIndicatorCell.init()`.
    #[cfg_attr(rydshift, rydshift_tool::apple(init = "init()"))]
    pub fn new(main: MainThread) -> NsLevelIndicatorCell {
        main.never()
    }
}

impl NsLevelIndicatorCell {
    /// `AppKit.NSLevelIndicatorCell.init(textCell:)`.
    #[cfg_attr(rydshift, rydshift_tool::apple(init = "init(textCell:)"))]
    pub fn with_text_cell(main: MainThread, string: &str) -> NsLevelIndicatorCell {
        let _ = string;
        main.never()
    }

    /// `AppKit.NSLevelIndicatorCell.init(imageCell:)`.
    #[cfg_attr(rydshift, rydshift_tool::apple(init = "init(imageCell:)"))]
    pub fn with_image_cell(main: MainThread, image: Option<&NsImage>) -> NsLevelIndicatorCell {
        let _ = image;
        main.never()
    }

    /// `AppKit.NSLevelIndicatorCell.init(coder:)`.
    #[cfg_attr(rydshift, rydshift_tool::apple(init = "init(coder:)"))]
    pub fn with_coder(main: MainThread, coder: &NsCoder) -> NsLevelIndicatorCell {
        let _ = coder;
        main.never()
    }
}
