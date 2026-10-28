// AppKit, the Mac's interface.
//
// Written by `tooling/apple/` from the symbol graphs of Xcode build 17F42's SDKs:
// `pixi run generate:apple` writes it again; never edit it.

/// `AppKit.NSPressGestureRecognizer`.
#[cfg_attr(
    rydshift,
    rydshift_tool::apple(class = "AppKit.NSPressGestureRecognizer", main_actor)
)]
pub struct NsPressGestureRecognizer {
    pub(crate) absent: Absent,
    /// Keeps the value on the main thread, which made it.
    local: PhantomData<*const ()>,
}

impl Clone for NsPressGestureRecognizer {
    #[cfg_attr(rydshift, rydshift_tool::apple(identity))]
    fn clone(&self) -> Self {
        let _ = self.local;
        match self.absent {}
    }
}

impl NsPressGestureRecognizer {
    /// The value as a `AppKit.NSGestureRecognizer`, a class it descends from.
    #[cfg_attr(rydshift, rydshift_tool::apple(upcast))]
    pub fn as_ns_gesture_recognizer(&self) -> NsGestureRecognizer {
        match self.absent {}
    }

    /// The value as a `ObjectiveC.NSObject`, a class it descends from.
    #[cfg_attr(rydshift, rydshift_tool::apple(upcast))]
    pub fn as_ns_object(&self) -> NsObject {
        match self.absent {}
    }

    /// The value, where `object` is a `AppKit.NSPressGestureRecognizer`.
    #[cfg_attr(rydshift, rydshift_tool::apple(downcast))]
    pub fn downcast(object: &NsObject) -> Option<NsPressGestureRecognizer> {
        let _ = object;
        None
    }

    /// Whether `other` is the same object.
    #[cfg_attr(rydshift, rydshift_tool::apple(identical))]
    pub fn identical(&self, other: &NsPressGestureRecognizer) -> bool {
        let _ = other;
        match self.absent {}
    }
}

impl NsPressGestureRecognizer {
    /// `AppKit.NSPressGestureRecognizer.buttonMask`.
    #[cfg_attr(rydshift, rydshift_tool::apple(property = "buttonMask"))]
    pub fn button_mask(&self) -> isize {
        match self.absent {}
    }

    /// Sets `AppKit.NSPressGestureRecognizer.buttonMask`.
    #[cfg_attr(rydshift, rydshift_tool::apple(property = "buttonMask", set))]
    pub fn set_button_mask(&self, value: isize) {
        let _ = value;
        match self.absent {}
    }

    /// `AppKit.NSPressGestureRecognizer.minimumPressDuration`.
    #[cfg_attr(rydshift, rydshift_tool::apple(property = "minimumPressDuration"))]
    pub fn minimum_press_duration(&self) -> f64 {
        match self.absent {}
    }

    /// Sets `AppKit.NSPressGestureRecognizer.minimumPressDuration`.
    #[cfg_attr(rydshift, rydshift_tool::apple(property = "minimumPressDuration", set))]
    pub fn set_minimum_press_duration(&self, value: f64) {
        let _ = value;
        match self.absent {}
    }

    /// `AppKit.NSPressGestureRecognizer.allowableMovement`.
    #[cfg_attr(rydshift, rydshift_tool::apple(property = "allowableMovement"))]
    pub fn allowable_movement(&self) -> f64 {
        match self.absent {}
    }

    /// Sets `AppKit.NSPressGestureRecognizer.allowableMovement`.
    #[cfg_attr(rydshift, rydshift_tool::apple(property = "allowableMovement", set))]
    pub fn set_allowable_movement(&self, value: f64) {
        let _ = value;
        match self.absent {}
    }

    /// `AppKit.NSPressGestureRecognizer.numberOfTouchesRequired`.
    #[cfg_attr(rydshift, rydshift_tool::apple(property = "numberOfTouchesRequired"))]
    pub fn number_of_touches_required(&self) -> isize {
        match self.absent {}
    }

    /// Sets `AppKit.NSPressGestureRecognizer.numberOfTouchesRequired`.
    #[cfg_attr(
        rydshift,
        rydshift_tool::apple(property = "numberOfTouchesRequired", set)
    )]
    pub fn set_number_of_touches_required(&self, value: isize) {
        let _ = value;
        match self.absent {}
    }

    /// `AppKit.NSPressGestureRecognizer.init(coder:)`.
    #[cfg_attr(rydshift, rydshift_tool::apple(init = "init(coder:)"))]
    pub fn with_coder(main: MainThread, coder: &NsCoder) -> Option<NsPressGestureRecognizer> {
        let _ = coder;
        main.never()
    }

    /// `AppKit.NSPressGestureRecognizer.init()`.
    #[cfg_attr(rydshift, rydshift_tool::apple(init = "init()"))]
    pub fn new(main: MainThread) -> NsPressGestureRecognizer {
        main.never()
    }
}

/// `AppKit.NSPressureConfiguration`.
#[cfg_attr(
    rydshift,
    rydshift_tool::apple(class = "AppKit.NSPressureConfiguration")
)]
pub struct NsPressureConfiguration {
    pub(crate) absent: Absent,
}

impl Clone for NsPressureConfiguration {
    #[cfg_attr(rydshift, rydshift_tool::apple(identity))]
    fn clone(&self) -> Self {
        match self.absent {}
    }
}

impl NsPressureConfiguration {
    /// The value as a `ObjectiveC.NSObject`, a class it descends from.
    #[cfg_attr(rydshift, rydshift_tool::apple(upcast))]
    pub fn as_ns_object(&self) -> NsObject {
        match self.absent {}
    }

    /// The value, where `object` is a `AppKit.NSPressureConfiguration`.
    #[cfg_attr(rydshift, rydshift_tool::apple(downcast))]
    pub fn downcast(object: &NsObject) -> Option<NsPressureConfiguration> {
        let _ = object;
        None
    }

    /// Whether `other` is the same object.
    #[cfg_attr(rydshift, rydshift_tool::apple(identical))]
    pub fn identical(&self, other: &NsPressureConfiguration) -> bool {
        let _ = other;
        match self.absent {}
    }
}

impl NsPressureConfiguration {
    /// `AppKit.NSPressureConfiguration.pressureBehavior`.
    #[cfg_attr(rydshift, rydshift_tool::apple(property = "pressureBehavior"))]
    pub fn pressure_behavior(&self) -> NsEventPressureBehavior {
        match self.absent {}
    }

    /// `AppKit.NSPressureConfiguration.init(pressureBehavior:)`.
    #[cfg_attr(rydshift, rydshift_tool::apple(init = "init(pressureBehavior:)"))]
    pub fn with_pressure_behavior(
        platform: Platform,
        pressure_behavior: NsEventPressureBehavior,
    ) -> NsPressureConfiguration {
        let _ = pressure_behavior;
        platform.never()
    }

    /// `AppKit.NSPressureConfiguration.set()`.
    #[cfg_attr(rydshift, rydshift_tool::apple(method = "set()"))]
    pub fn set(&self) {
        match self.absent {}
    }

    /// `AppKit.NSPressureConfiguration.init()`.
    #[cfg_attr(rydshift, rydshift_tool::apple(init = "init()"))]
    pub fn new(platform: Platform) -> NsPressureConfiguration {
        platform.never()
    }
}

/// `AppKit.NSPreviewRepresentingActivityItem`.
#[cfg_attr(
    rydshift,
    rydshift_tool::apple(class = "AppKit.NSPreviewRepresentingActivityItem")
)]
pub struct NsPreviewRepresentingActivityItem {
    pub(crate) absent: Absent,
}

impl Clone for NsPreviewRepresentingActivityItem {
    #[cfg_attr(rydshift, rydshift_tool::apple(identity))]
    fn clone(&self) -> Self {
        match self.absent {}
    }
}

impl NsPreviewRepresentingActivityItem {
    /// The value as a `ObjectiveC.NSObject`, a class it descends from.
    #[cfg_attr(rydshift, rydshift_tool::apple(upcast))]
    pub fn as_ns_object(&self) -> NsObject {
        match self.absent {}
    }

    /// The value, where `object` is a `AppKit.NSPreviewRepresentingActivityItem`.
    #[cfg_attr(rydshift, rydshift_tool::apple(downcast))]
    pub fn downcast(object: &NsObject) -> Option<NsPreviewRepresentingActivityItem> {
        let _ = object;
        None
    }

    /// Whether `other` is the same object.
    #[cfg_attr(rydshift, rydshift_tool::apple(identical))]
    pub fn identical(&self, other: &NsPreviewRepresentingActivityItem) -> bool {
        let _ = other;
        match self.absent {}
    }
}
