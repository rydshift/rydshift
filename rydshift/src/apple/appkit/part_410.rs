// AppKit, the Mac's interface.
//
// Written by `tooling/apple/` from the symbol graphs of Xcode build 17F42's SDKs:
// `pixi run generate:apple` writes it again; never edit it.

impl NsStatusItem {
    /// `AppKit.NSStatusItem.variableLength`.
    #[cfg_attr(rydshift, rydshift_tool::apple(static_property = "variableLength"))]
    pub fn variable_length(platform: Platform) -> f64 {
        platform.never()
    }

    /// `AppKit.NSStatusItem.squareLength`.
    #[cfg_attr(rydshift, rydshift_tool::apple(static_property = "squareLength"))]
    pub fn square_length(platform: Platform) -> f64 {
        platform.never()
    }

    /// `AppKit.NSStatusItem.init()`.
    #[cfg_attr(rydshift, rydshift_tool::apple(init = "init()"))]
    pub fn new(platform: Platform) -> NsStatusItem {
        platform.never()
    }
}

/// `AppKit.NSStatusItem.Behavior`.
#[cfg_attr(
    rydshift,
    rydshift_tool::apple(raw = "AppKit.NSStatusItem.Behavior", options)
)]
#[derive(Clone, Copy, PartialEq, Eq, Hash, Debug)]
pub struct NsStatusItemBehavior(pub usize);

impl std::ops::BitOr for NsStatusItemBehavior {
    type Output = NsStatusItemBehavior;

    fn bitor(self, other: NsStatusItemBehavior) -> NsStatusItemBehavior {
        NsStatusItemBehavior(self.0 | other.0)
    }
}

impl NsStatusItemBehavior {
    /// `AppKit.NSStatusItem.Behavior.removalAllowed`.
    pub const REMOVAL_ALLOWED: NsStatusItemBehavior = NsStatusItemBehavior(2);

    /// `AppKit.NSStatusItem.Behavior.terminationOnRemoval`.
    pub const TERMINATION_ON_REMOVAL: NsStatusItemBehavior = NsStatusItemBehavior(4);
}

/// `AppKit.NSStepper`.
#[cfg_attr(rydshift, rydshift_tool::apple(class = "AppKit.NSStepper", main_actor))]
pub struct NsStepper {
    pub(crate) absent: Absent,
    /// Keeps the value on the main thread, which made it.
    local: PhantomData<*const ()>,
}

impl Clone for NsStepper {
    #[cfg_attr(rydshift, rydshift_tool::apple(identity))]
    fn clone(&self) -> Self {
        let _ = self.local;
        match self.absent {}
    }
}

impl NsStepper {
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

    /// The value, where `object` is a `AppKit.NSStepper`.
    #[cfg_attr(rydshift, rydshift_tool::apple(downcast))]
    pub fn downcast(object: &NsObject) -> Option<NsStepper> {
        let _ = object;
        None
    }

    /// Whether `other` is the same object.
    #[cfg_attr(rydshift, rydshift_tool::apple(identical))]
    pub fn identical(&self, other: &NsStepper) -> bool {
        let _ = other;
        match self.absent {}
    }
}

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

    /// `AppKit.NSStepper.accessibilityLabel()`.
    #[cfg_attr(rydshift, rydshift_tool::apple(method = "accessibilityLabel()"))]
    pub fn accessibility_label(&self) -> Option<String> {
        match self.absent {}
    }

    /// `AppKit.NSStepper.accessibilityPerformIncrement()`.
    #[cfg_attr(
        rydshift,
        rydshift_tool::apple(method = "accessibilityPerformIncrement()")
    )]
    pub fn accessibility_perform_increment(&self) -> bool {
        match self.absent {}
    }

    /// `AppKit.NSStepper.accessibilityPerformDecrement()`.
    #[cfg_attr(
        rydshift,
        rydshift_tool::apple(method = "accessibilityPerformDecrement()")
    )]
    pub fn accessibility_perform_decrement(&self) -> bool {
        match self.absent {}
    }
}
