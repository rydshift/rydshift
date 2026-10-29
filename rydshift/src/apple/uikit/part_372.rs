// UIKit, the interface of iOS and Mac Catalyst.
//
// Written by `tooling/apple/` from the symbol graphs of Xcode build 17F42's SDKs:
// `pixi run generate:apple` writes it again; never edit it.

impl UiStepper {
    /// `UIKit.UIStepper.isContinuous`.
    #[cfg_attr(rydshift, rydshift_tool::apple(property = "isContinuous"))]
    pub fn is_continuous(&self) -> bool {
        match self.absent {}
    }

    /// Sets `UIKit.UIStepper.isContinuous`.
    #[cfg_attr(rydshift, rydshift_tool::apple(property = "isContinuous", set))]
    pub fn set_is_continuous(&self, value: bool) {
        let _ = value;
        match self.absent {}
    }

    /// `UIKit.UIStepper.autorepeat`.
    #[cfg_attr(rydshift, rydshift_tool::apple(property = "autorepeat"))]
    pub fn autorepeat(&self) -> bool {
        match self.absent {}
    }

    /// Sets `UIKit.UIStepper.autorepeat`.
    #[cfg_attr(rydshift, rydshift_tool::apple(property = "autorepeat", set))]
    pub fn set_autorepeat(&self, value: bool) {
        let _ = value;
        match self.absent {}
    }

    /// `UIKit.UIStepper.wraps`.
    #[cfg_attr(rydshift, rydshift_tool::apple(property = "wraps"))]
    pub fn wraps(&self) -> bool {
        match self.absent {}
    }

    /// Sets `UIKit.UIStepper.wraps`.
    #[cfg_attr(rydshift, rydshift_tool::apple(property = "wraps", set))]
    pub fn set_wraps(&self, value: bool) {
        let _ = value;
        match self.absent {}
    }

    /// `UIKit.UIStepper.value`.
    #[cfg_attr(rydshift, rydshift_tool::apple(property = "value"))]
    pub fn value(&self) -> f64 {
        match self.absent {}
    }

    /// Sets `UIKit.UIStepper.value`.
    #[cfg_attr(rydshift, rydshift_tool::apple(property = "value", set))]
    pub fn set_value(&self, value: f64) {
        let _ = value;
        match self.absent {}
    }

    /// `UIKit.UIStepper.minimumValue`.
    #[cfg_attr(rydshift, rydshift_tool::apple(property = "minimumValue"))]
    pub fn minimum_value(&self) -> f64 {
        match self.absent {}
    }

    /// Sets `UIKit.UIStepper.minimumValue`.
    #[cfg_attr(rydshift, rydshift_tool::apple(property = "minimumValue", set))]
    pub fn set_minimum_value(&self, value: f64) {
        let _ = value;
        match self.absent {}
    }
}

impl UiStepper {
    /// `UIKit.UIStepper.maximumValue`.
    #[cfg_attr(rydshift, rydshift_tool::apple(property = "maximumValue"))]
    pub fn maximum_value(&self) -> f64 {
        match self.absent {}
    }

    /// Sets `UIKit.UIStepper.maximumValue`.
    #[cfg_attr(rydshift, rydshift_tool::apple(property = "maximumValue", set))]
    pub fn set_maximum_value(&self, value: f64) {
        let _ = value;
        match self.absent {}
    }

    /// `UIKit.UIStepper.stepValue`.
    #[cfg_attr(rydshift, rydshift_tool::apple(property = "stepValue"))]
    pub fn step_value(&self) -> f64 {
        match self.absent {}
    }

    /// Sets `UIKit.UIStepper.stepValue`.
    #[cfg_attr(rydshift, rydshift_tool::apple(property = "stepValue", set))]
    pub fn set_step_value(&self, value: f64) {
        let _ = value;
        match self.absent {}
    }

    /// `UIKit.UIStepper.setBackgroundImage(_:for:)`.
    #[cfg_attr(rydshift, rydshift_tool::apple(method = "setBackgroundImage(_:for:)"))]
    pub fn set_background_image(&self, image: Option<&UiImage>, state: UiControlState) {
        let _ = (image, state);
        match self.absent {}
    }

    /// `UIKit.UIStepper.backgroundImage(for:)`.
    #[cfg_attr(rydshift, rydshift_tool::apple(method = "backgroundImage(for:)"))]
    pub fn background_image(&self, state: UiControlState) -> Option<UiImage> {
        let _ = state;
        match self.absent {}
    }

    /// `UIKit.UIStepper.setDividerImage(_:forLeftSegmentState:rightSegmentState:)`.
    #[cfg_attr(
        rydshift,
        rydshift_tool::apple(method = "setDividerImage(_:forLeftSegmentState:rightSegmentState:)")
    )]
    pub fn set_divider_image(
        &self,
        image: Option<&UiImage>,
        left_state: UiControlState,
        right_state: UiControlState,
    ) {
        let _ = (image, left_state, right_state);
        match self.absent {}
    }

    /// `UIKit.UIStepper.dividerImage(forLeftSegmentState:rightSegmentState:)`.
    #[cfg_attr(
        rydshift,
        rydshift_tool::apple(method = "dividerImage(forLeftSegmentState:rightSegmentState:)")
    )]
    pub fn divider_image(&self, state: UiControlState, state_: UiControlState) -> Option<UiImage> {
        let _ = (state, state_);
        match self.absent {}
    }

    /// `UIKit.UIStepper.setIncrementImage(_:for:)`.
    #[cfg_attr(rydshift, rydshift_tool::apple(method = "setIncrementImage(_:for:)"))]
    pub fn set_increment_image(&self, image: Option<&UiImage>, state: UiControlState) {
        let _ = (image, state);
        match self.absent {}
    }

    /// `UIKit.UIStepper.incrementImage(for:)`.
    #[cfg_attr(rydshift, rydshift_tool::apple(method = "incrementImage(for:)"))]
    pub fn increment_image(&self, state: UiControlState) -> Option<UiImage> {
        let _ = state;
        match self.absent {}
    }
}

impl UiStepper {
    /// `UIKit.UIStepper.setDecrementImage(_:for:)`.
    #[cfg_attr(rydshift, rydshift_tool::apple(method = "setDecrementImage(_:for:)"))]
    pub fn set_decrement_image(&self, image: Option<&UiImage>, state: UiControlState) {
        let _ = (image, state);
        match self.absent {}
    }

    /// `UIKit.UIStepper.decrementImage(for:)`.
    #[cfg_attr(rydshift, rydshift_tool::apple(method = "decrementImage(for:)"))]
    pub fn decrement_image(&self, state: UiControlState) -> Option<UiImage> {
        let _ = state;
        match self.absent {}
    }

    /// `UIKit.UIStepper.init(frame:)`.
    #[cfg_attr(rydshift, rydshift_tool::apple(init = "init(frame:)"))]
    pub fn with_frame(main: MainThread, frame: CgRect) -> UiStepper {
        let _ = frame;
        main.never()
    }

    /// `UIKit.UIStepper.init(coder:)`.
    #[cfg_attr(rydshift, rydshift_tool::apple(init = "init(coder:)"))]
    pub fn with_coder(main: MainThread, coder: &NsCoder) -> Option<UiStepper> {
        let _ = coder;
        main.never()
    }

    /// `UIKit.UIStepper.init(frame:primaryAction:)`.
    #[cfg_attr(rydshift, rydshift_tool::apple(init = "init(frame:primaryAction:)"))]
    pub fn with_frame_primary_action(
        main: MainThread,
        frame: CgRect,
        primary_action: Option<&UiAction>,
    ) -> UiStepper {
        let _ = (frame, primary_action);
        main.never()
    }

    /// `UIKit.UIStepper.init()`.
    #[cfg_attr(rydshift, rydshift_tool::apple(init = "init()"))]
    pub fn new(main: MainThread) -> UiStepper {
        main.never()
    }
}
