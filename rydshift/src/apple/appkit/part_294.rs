// AppKit, the Mac's interface.
//
// Written by `tooling/apple/` from the symbol graphs of Xcode build 17F42's SDKs:
// `pixi run generate:apple` writes it again; never edit it.

impl NsStepper {
    /// `AppKit.NSStepper.minValue`.
    #[cfg_attr(rydshift, rydshift_tool::apple(property = "minValue"))]
    pub fn min_value(&self) -> f64 {
        match self.absent {}
    }

    /// Sets `AppKit.NSStepper.minValue`.
    #[cfg_attr(rydshift, rydshift_tool::apple(property = "minValue", set))]
    pub fn set_min_value(&self, value: f64) {
        let _ = value;
        match self.absent {}
    }

    /// `AppKit.NSStepper.maxValue`.
    #[cfg_attr(rydshift, rydshift_tool::apple(property = "maxValue"))]
    pub fn max_value(&self) -> f64 {
        match self.absent {}
    }

    /// Sets `AppKit.NSStepper.maxValue`.
    #[cfg_attr(rydshift, rydshift_tool::apple(property = "maxValue", set))]
    pub fn set_max_value(&self, value: f64) {
        let _ = value;
        match self.absent {}
    }

    /// `AppKit.NSStepper.increment`.
    #[cfg_attr(rydshift, rydshift_tool::apple(property = "increment"))]
    pub fn increment(&self) -> f64 {
        match self.absent {}
    }

    /// Sets `AppKit.NSStepper.increment`.
    #[cfg_attr(rydshift, rydshift_tool::apple(property = "increment", set))]
    pub fn set_increment(&self, value: f64) {
        let _ = value;
        match self.absent {}
    }

    /// `AppKit.NSStepper.valueWraps`.
    #[cfg_attr(rydshift, rydshift_tool::apple(property = "valueWraps"))]
    pub fn value_wraps(&self) -> bool {
        match self.absent {}
    }

    /// Sets `AppKit.NSStepper.valueWraps`.
    #[cfg_attr(rydshift, rydshift_tool::apple(property = "valueWraps", set))]
    pub fn set_value_wraps(&self, value: bool) {
        let _ = value;
        match self.absent {}
    }

    /// `AppKit.NSStepper.autorepeat`.
    #[cfg_attr(rydshift, rydshift_tool::apple(property = "autorepeat"))]
    pub fn autorepeat(&self) -> bool {
        match self.absent {}
    }

    /// Sets `AppKit.NSStepper.autorepeat`.
    #[cfg_attr(rydshift, rydshift_tool::apple(property = "autorepeat", set))]
    pub fn set_autorepeat(&self, value: bool) {
        let _ = value;
        match self.absent {}
    }
}

impl NsStepper {
    /// `AppKit.NSStepper.init(frame:)`.
    #[cfg_attr(rydshift, rydshift_tool::apple(init = "init(frame:)"))]
    pub fn with_frame(main: MainThread, frame_rect: CgRect) -> NsStepper {
        let _ = frame_rect;
        main.never()
    }

    /// `AppKit.NSStepper.init(coder:)`.
    #[cfg_attr(rydshift, rydshift_tool::apple(init = "init(coder:)"))]
    pub fn with_coder(main: MainThread, coder: &NsCoder) -> Option<NsStepper> {
        let _ = coder;
        main.never()
    }

    /// `AppKit.NSStepper.init()`.
    #[cfg_attr(rydshift, rydshift_tool::apple(init = "init()"))]
    pub fn new(main: MainThread) -> NsStepper {
        main.never()
    }
}

/// `AppKit.NSStepperCell`.
#[cfg_attr(
    rydshift,
    rydshift_tool::apple(class = "AppKit.NSStepperCell", main_actor)
)]
pub struct NsStepperCell {
    pub(crate) absent: Absent,
    /// Keeps the value on the main thread, which made it.
    local: PhantomData<*const ()>,
}

impl Clone for NsStepperCell {
    #[cfg_attr(rydshift, rydshift_tool::apple(identity))]
    fn clone(&self) -> Self {
        let _ = self.local;
        match self.absent {}
    }
}

impl NsStepperCell {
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

    /// The value, where `object` is a `AppKit.NSStepperCell`.
    #[cfg_attr(rydshift, rydshift_tool::apple(downcast))]
    pub fn downcast(object: &NsObject) -> Option<NsStepperCell> {
        let _ = object;
        None
    }

    /// Whether `other` is the same object.
    #[cfg_attr(rydshift, rydshift_tool::apple(identical))]
    pub fn identical(&self, other: &NsStepperCell) -> bool {
        let _ = other;
        match self.absent {}
    }
}

impl NsStepperCell {
    /// `AppKit.NSStepperCell.minValue`.
    #[cfg_attr(rydshift, rydshift_tool::apple(property = "minValue"))]
    pub fn min_value(&self) -> f64 {
        match self.absent {}
    }

    /// Sets `AppKit.NSStepperCell.minValue`.
    #[cfg_attr(rydshift, rydshift_tool::apple(property = "minValue", set))]
    pub fn set_min_value(&self, value: f64) {
        let _ = value;
        match self.absent {}
    }

    /// `AppKit.NSStepperCell.maxValue`.
    #[cfg_attr(rydshift, rydshift_tool::apple(property = "maxValue"))]
    pub fn max_value(&self) -> f64 {
        match self.absent {}
    }

    /// Sets `AppKit.NSStepperCell.maxValue`.
    #[cfg_attr(rydshift, rydshift_tool::apple(property = "maxValue", set))]
    pub fn set_max_value(&self, value: f64) {
        let _ = value;
        match self.absent {}
    }

    /// `AppKit.NSStepperCell.increment`.
    #[cfg_attr(rydshift, rydshift_tool::apple(property = "increment"))]
    pub fn increment(&self) -> f64 {
        match self.absent {}
    }

    /// Sets `AppKit.NSStepperCell.increment`.
    #[cfg_attr(rydshift, rydshift_tool::apple(property = "increment", set))]
    pub fn set_increment(&self, value: f64) {
        let _ = value;
        match self.absent {}
    }

    /// `AppKit.NSStepperCell.valueWraps`.
    #[cfg_attr(rydshift, rydshift_tool::apple(property = "valueWraps"))]
    pub fn value_wraps(&self) -> bool {
        match self.absent {}
    }

    /// Sets `AppKit.NSStepperCell.valueWraps`.
    #[cfg_attr(rydshift, rydshift_tool::apple(property = "valueWraps", set))]
    pub fn set_value_wraps(&self, value: bool) {
        let _ = value;
        match self.absent {}
    }

    /// `AppKit.NSStepperCell.autorepeat`.
    #[cfg_attr(rydshift, rydshift_tool::apple(property = "autorepeat"))]
    pub fn autorepeat(&self) -> bool {
        match self.absent {}
    }

    /// Sets `AppKit.NSStepperCell.autorepeat`.
    #[cfg_attr(rydshift, rydshift_tool::apple(property = "autorepeat", set))]
    pub fn set_autorepeat(&self, value: bool) {
        let _ = value;
        match self.absent {}
    }
}
