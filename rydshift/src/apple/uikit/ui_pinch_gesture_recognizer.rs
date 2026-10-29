// UIKit, the interface of iOS and Mac Catalyst.
//
// Written by `tooling/apple/` from the symbol graphs of Xcode build 17F42's SDKs:
// `pixi run generate:apple` writes it again; never edit it.

/// `UIKit.UIPinchGestureRecognizer`.
#[cfg_attr(
    rydshift,
    rydshift_tool::apple(class = "UIKit.UIPinchGestureRecognizer", main_actor)
)]
pub struct UiPinchGestureRecognizer {
    pub(crate) absent: Absent,
    /// Keeps the value on the main thread, which made it.
    local: PhantomData<*const ()>,
}

impl Clone for UiPinchGestureRecognizer {
    #[cfg_attr(rydshift, rydshift_tool::apple(identity))]
    fn clone(&self) -> Self {
        let _ = self.local;
        match self.absent {}
    }
}

impl UiPinchGestureRecognizer {
    /// The value as a `UIKit.UIGestureRecognizer`, a class it descends from.
    #[cfg_attr(rydshift, rydshift_tool::apple(upcast))]
    pub fn as_ui_gesture_recognizer(&self) -> UiGestureRecognizer {
        match self.absent {}
    }

    /// The value as a `ObjectiveC.NSObject`, a class it descends from.
    #[cfg_attr(rydshift, rydshift_tool::apple(upcast))]
    pub fn as_ns_object(&self) -> NsObject {
        match self.absent {}
    }

    /// The value, where `object` is a `UIKit.UIPinchGestureRecognizer`.
    #[cfg_attr(rydshift, rydshift_tool::apple(downcast))]
    pub fn downcast(object: &NsObject) -> Option<UiPinchGestureRecognizer> {
        let _ = object;
        None
    }

    /// Whether `other` is the same object.
    #[cfg_attr(rydshift, rydshift_tool::apple(identical))]
    pub fn identical(&self, other: &UiPinchGestureRecognizer) -> bool {
        let _ = other;
        match self.absent {}
    }
}

impl UiPinchGestureRecognizer {
    /// `UIKit.UIPinchGestureRecognizer.scale`.
    #[cfg_attr(rydshift, rydshift_tool::apple(property = "scale"))]
    pub fn scale(&self) -> f64 {
        match self.absent {}
    }

    /// Sets `UIKit.UIPinchGestureRecognizer.scale`.
    #[cfg_attr(rydshift, rydshift_tool::apple(property = "scale", set))]
    pub fn set_scale(&self, value: f64) {
        let _ = value;
        match self.absent {}
    }

    /// `UIKit.UIPinchGestureRecognizer.velocity`.
    #[cfg_attr(rydshift, rydshift_tool::apple(property = "velocity"))]
    pub fn velocity(&self) -> f64 {
        match self.absent {}
    }

    /// `UIKit.UIPinchGestureRecognizer.init()`.
    #[cfg_attr(rydshift, rydshift_tool::apple(init = "init()"))]
    pub fn new(main: MainThread) -> UiPinchGestureRecognizer {
        main.never()
    }

    /// `UIKit.UIPinchGestureRecognizer.init(coder:)`.
    #[cfg_attr(rydshift, rydshift_tool::apple(init = "init(coder:)"))]
    pub fn with_coder(main: MainThread, coder: &NsCoder) -> Option<UiPinchGestureRecognizer> {
        let _ = coder;
        main.never()
    }
}

/// `UIKit.UIPointerAccessory`.
#[cfg_attr(
    rydshift,
    rydshift_tool::apple(class = "UIKit.UIPointerAccessory", main_actor)
)]
pub struct UiPointerAccessory {
    pub(crate) absent: Absent,
    /// Keeps the value on the main thread, which made it.
    local: PhantomData<*const ()>,
}

impl Clone for UiPointerAccessory {
    #[cfg_attr(rydshift, rydshift_tool::apple(identity))]
    fn clone(&self) -> Self {
        let _ = self.local;
        match self.absent {}
    }
}

impl UiPointerAccessory {
    /// The value as a `ObjectiveC.NSObject`, a class it descends from.
    #[cfg_attr(rydshift, rydshift_tool::apple(upcast))]
    pub fn as_ns_object(&self) -> NsObject {
        match self.absent {}
    }

    /// The value, where `object` is a `UIKit.UIPointerAccessory`.
    #[cfg_attr(rydshift, rydshift_tool::apple(downcast))]
    pub fn downcast(object: &NsObject) -> Option<UiPointerAccessory> {
        let _ = object;
        None
    }

    /// Whether `other` is the same object.
    #[cfg_attr(rydshift, rydshift_tool::apple(identical))]
    pub fn identical(&self, other: &UiPointerAccessory) -> bool {
        let _ = other;
        match self.absent {}
    }
}

impl UiPointerAccessory {
    /// `UIKit.UIPointerAccessory.arrow(_:)`.
    #[cfg_attr(rydshift, rydshift_tool::apple(static_method = "arrow(_:)"))]
    pub fn arrow(main: MainThread, position: &UiPointerAccessoryPosition) -> UiPointerAccessory {
        let _ = position;
        main.never()
    }

    /// `UIKit.UIPointerAccessory.orientationMatchesAngle`.
    #[cfg_attr(rydshift, rydshift_tool::apple(property = "orientationMatchesAngle"))]
    pub fn orientation_matches_angle(&self) -> bool {
        match self.absent {}
    }

    /// Sets `UIKit.UIPointerAccessory.orientationMatchesAngle`.
    #[cfg_attr(
        rydshift,
        rydshift_tool::apple(property = "orientationMatchesAngle", set)
    )]
    pub fn set_orientation_matches_angle(&self, value: bool) {
        let _ = value;
        match self.absent {}
    }

    /// `UIKit.UIPointerAccessory.init()`.
    #[cfg_attr(rydshift, rydshift_tool::apple(init = "init()"))]
    pub fn new(main: MainThread) -> UiPointerAccessory {
        main.never()
    }
}

/// `UIKit.UIPointerAccessory.Position`.
#[cfg_attr(
    rydshift,
    rydshift_tool::apple(structure = "UIKit.UIPointerAccessory.Position")
)]
pub struct UiPointerAccessoryPosition {
    pub(crate) absent: Absent,
}

impl Clone for UiPointerAccessoryPosition {
    #[cfg_attr(rydshift, rydshift_tool::apple(identity))]
    fn clone(&self) -> Self {
        match self.absent {}
    }
}
