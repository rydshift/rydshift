// AppKit, the Mac's interface.
//
// Written by `tooling/apple/` from the symbol graphs of Xcode build 17F42's SDKs:
// `pixi run generate:apple` writes it again; never edit it.

impl NsSliderAccessoryBehavior {
    /// `AppKit.NSSliderAccessoryBehavior.automatic`.
    #[cfg_attr(rydshift, rydshift_tool::apple(static_property = "automatic"))]
    pub fn automatic(main: MainThread) -> NsSliderAccessoryBehavior {
        main.never()
    }

    /// `AppKit.NSSliderAccessoryBehavior.valueStep`.
    #[cfg_attr(rydshift, rydshift_tool::apple(static_property = "valueStep"))]
    pub fn value_step(main: MainThread) -> NsSliderAccessoryBehavior {
        main.never()
    }

    /// `AppKit.NSSliderAccessoryBehavior.valueReset`.
    #[cfg_attr(rydshift, rydshift_tool::apple(static_property = "valueReset"))]
    pub fn value_reset(main: MainThread) -> NsSliderAccessoryBehavior {
        main.never()
    }

    /// `AppKit.NSSliderAccessoryBehavior.init(handler:)`.
    #[cfg_attr(
        rydshift,
        rydshift_tool::apple(init = "init(handler:)", callback = "main")
    )]
    pub fn with_handler(
        main: MainThread,
        handler: Box<dyn FnMut(NsSliderAccessory)>,
    ) -> NsSliderAccessoryBehavior {
        let _ = handler;
        main.never()
    }

    /// `AppKit.NSSliderAccessoryBehavior.handleAction(_:)`.
    #[cfg_attr(rydshift, rydshift_tool::apple(method = "handleAction(_:)"))]
    pub fn handle_action(&self, sender: &NsSliderAccessory) {
        let _ = sender;
        match self.absent {}
    }

    /// `AppKit.NSSliderAccessoryBehavior.init(coder:)`.
    #[cfg_attr(rydshift, rydshift_tool::apple(init = "init(coder:)"))]
    pub fn with_coder(main: MainThread, coder: &NsCoder) -> Option<NsSliderAccessoryBehavior> {
        let _ = coder;
        main.never()
    }

    /// `AppKit.NSSliderAccessoryBehavior.init()`.
    #[cfg_attr(rydshift, rydshift_tool::apple(init = "init()"))]
    pub fn new(main: MainThread) -> NsSliderAccessoryBehavior {
        main.never()
    }
}

/// `AppKit.NSSliderAccessory.Width`.
#[cfg_attr(
    rydshift,
    rydshift_tool::apple(structure = "AppKit.NSSliderAccessory.Width")
)]
pub struct NsSliderAccessoryWidth {
    pub(crate) absent: Absent,
}

impl Clone for NsSliderAccessoryWidth {
    #[cfg_attr(rydshift, rydshift_tool::apple(identity))]
    fn clone(&self) -> Self {
        match self.absent {}
    }
}

impl NsSliderAccessoryWidth {
    /// `AppKit.NSSliderAccessory.Width.init(_:)`.
    #[cfg_attr(rydshift, rydshift_tool::apple(init = "init(_:)", main_actor))]
    pub fn new(main: MainThread, raw_value: f64) -> NsSliderAccessoryWidth {
        let _ = raw_value;
        main.never()
    }

    /// `AppKit.NSSliderAccessory.Width.init(rawValue:)`.
    #[cfg_attr(rydshift, rydshift_tool::apple(init = "init(rawValue:)", main_actor))]
    pub fn with_raw_value(main: MainThread, raw_value: f64) -> NsSliderAccessoryWidth {
        let _ = raw_value;
        main.never()
    }

    /// `AppKit.NSSliderAccessory.Width.default`.
    #[cfg_attr(
        rydshift,
        rydshift_tool::apple(static_property = "default", main_actor)
    )]
    pub fn default(main: MainThread) -> NsSliderAccessoryWidth {
        main.never()
    }

    /// `AppKit.NSSliderAccessory.Width.wide`.
    #[cfg_attr(rydshift, rydshift_tool::apple(static_property = "wide", main_actor))]
    pub fn wide(main: MainThread) -> NsSliderAccessoryWidth {
        main.never()
    }
}

/// `AppKit.NSSliderCell`.
#[cfg_attr(
    rydshift,
    rydshift_tool::apple(class = "AppKit.NSSliderCell", main_actor)
)]
pub struct NsSliderCell {
    pub(crate) absent: Absent,
    /// Keeps the value on the main thread, which made it.
    local: PhantomData<*const ()>,
}

impl Clone for NsSliderCell {
    #[cfg_attr(rydshift, rydshift_tool::apple(identity))]
    fn clone(&self) -> Self {
        let _ = self.local;
        match self.absent {}
    }
}

impl NsSliderCell {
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

    /// The value, where `object` is a `AppKit.NSSliderCell`.
    #[cfg_attr(rydshift, rydshift_tool::apple(downcast))]
    pub fn downcast(object: &NsObject) -> Option<NsSliderCell> {
        let _ = object;
        None
    }

    /// Whether `other` is the same object.
    #[cfg_attr(rydshift, rydshift_tool::apple(identical))]
    pub fn identical(&self, other: &NsSliderCell) -> bool {
        let _ = other;
        match self.absent {}
    }
}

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
