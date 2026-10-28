// AppKit, the Mac's interface.
//
// Written by `tooling/apple/` from the symbol graphs of Xcode build 17F42's SDKs:
// `pixi run generate:apple` writes it again; never edit it.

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
}

/// `AppKit.NSSliderAccessory`.
#[cfg_attr(
    rydshift,
    rydshift_tool::apple(class = "AppKit.NSSliderAccessory", main_actor)
)]
pub struct NsSliderAccessory {
    pub(crate) absent: Absent,
    /// Keeps the value on the main thread, which made it.
    local: PhantomData<*const ()>,
}

impl Clone for NsSliderAccessory {
    #[cfg_attr(rydshift, rydshift_tool::apple(identity))]
    fn clone(&self) -> Self {
        let _ = self.local;
        match self.absent {}
    }
}

impl NsSliderAccessory {
    /// The value as a `ObjectiveC.NSObject`, a class it descends from.
    #[cfg_attr(rydshift, rydshift_tool::apple(upcast))]
    pub fn as_ns_object(&self) -> NsObject {
        match self.absent {}
    }

    /// The value, where `object` is a `AppKit.NSSliderAccessory`.
    #[cfg_attr(rydshift, rydshift_tool::apple(downcast))]
    pub fn downcast(object: &NsObject) -> Option<NsSliderAccessory> {
        let _ = object;
        None
    }

    /// Whether `other` is the same object.
    #[cfg_attr(rydshift, rydshift_tool::apple(identical))]
    pub fn identical(&self, other: &NsSliderAccessory) -> bool {
        let _ = other;
        match self.absent {}
    }
}

impl NsSliderAccessory {
    /// `AppKit.NSSliderAccessory.init(image:)`.
    #[cfg_attr(rydshift, rydshift_tool::apple(init = "init(image:)"))]
    pub fn with_image(main: MainThread, image: &NsImage) -> NsSliderAccessory {
        let _ = image;
        main.never()
    }

    /// `AppKit.NSSliderAccessory.behavior`.
    #[cfg_attr(rydshift, rydshift_tool::apple(property = "behavior"))]
    pub fn behavior(&self) -> NsSliderAccessoryBehavior {
        match self.absent {}
    }

    /// Sets `AppKit.NSSliderAccessory.behavior`.
    #[cfg_attr(rydshift, rydshift_tool::apple(property = "behavior", set))]
    pub fn set_behavior(&self, value: &NsSliderAccessoryBehavior) {
        let _ = value;
        match self.absent {}
    }

    /// `AppKit.NSSliderAccessory.isEnabled`.
    #[cfg_attr(rydshift, rydshift_tool::apple(property = "isEnabled"))]
    pub fn is_enabled(&self) -> bool {
        match self.absent {}
    }

    /// Sets `AppKit.NSSliderAccessory.isEnabled`.
    #[cfg_attr(rydshift, rydshift_tool::apple(property = "isEnabled", set))]
    pub fn set_is_enabled(&self, value: bool) {
        let _ = value;
        match self.absent {}
    }

    /// `AppKit.NSSliderAccessory.init(coder:)`.
    #[cfg_attr(rydshift, rydshift_tool::apple(init = "init(coder:)"))]
    pub fn with_coder(main: MainThread, coder: &NsCoder) -> Option<NsSliderAccessory> {
        let _ = coder;
        main.never()
    }

    /// `AppKit.NSSliderAccessory.init()`.
    #[cfg_attr(rydshift, rydshift_tool::apple(init = "init()"))]
    pub fn new(main: MainThread) -> NsSliderAccessory {
        main.never()
    }
}

/// `AppKit.NSSliderAccessoryBehavior`.
#[cfg_attr(
    rydshift,
    rydshift_tool::apple(class = "AppKit.NSSliderAccessoryBehavior", main_actor)
)]
pub struct NsSliderAccessoryBehavior {
    pub(crate) absent: Absent,
    /// Keeps the value on the main thread, which made it.
    local: PhantomData<*const ()>,
}

impl Clone for NsSliderAccessoryBehavior {
    #[cfg_attr(rydshift, rydshift_tool::apple(identity))]
    fn clone(&self) -> Self {
        let _ = self.local;
        match self.absent {}
    }
}

impl NsSliderAccessoryBehavior {
    /// The value as a `ObjectiveC.NSObject`, a class it descends from.
    #[cfg_attr(rydshift, rydshift_tool::apple(upcast))]
    pub fn as_ns_object(&self) -> NsObject {
        match self.absent {}
    }

    /// The value, where `object` is a `AppKit.NSSliderAccessoryBehavior`.
    #[cfg_attr(rydshift, rydshift_tool::apple(downcast))]
    pub fn downcast(object: &NsObject) -> Option<NsSliderAccessoryBehavior> {
        let _ = object;
        None
    }

    /// Whether `other` is the same object.
    #[cfg_attr(rydshift, rydshift_tool::apple(identical))]
    pub fn identical(&self, other: &NsSliderAccessoryBehavior) -> bool {
        let _ = other;
        match self.absent {}
    }
}
