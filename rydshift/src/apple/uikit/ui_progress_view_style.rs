// UIKit, the interface of iOS and Mac Catalyst.
//
// Written by `tooling/apple/` from the symbol graphs of Xcode build 17F42's SDKs:
// `pixi run generate:apple` writes it again; never edit it.

/// `UIKit.UIProgressView.Style`.
#[cfg_attr(rydshift, rydshift_tool::apple(cases = "UIKit.UIProgressView.Style"))]
#[derive(Clone, Copy, PartialEq, Eq, Hash, Debug)]
pub enum UiProgressViewStyle {
    #[cfg_attr(rydshift, rydshift_tool::apple(case = "default"))]
    Default,
    #[cfg_attr(rydshift, rydshift_tool::apple(case = "bar"))]
    Bar,
}

/// `UIKit.UIPushBehavior`.
#[cfg_attr(
    rydshift,
    rydshift_tool::apple(class = "UIKit.UIPushBehavior", main_actor)
)]
pub struct UiPushBehavior {
    pub(crate) absent: Absent,
    /// Keeps the value on the main thread, which made it.
    local: PhantomData<*const ()>,
}

impl Clone for UiPushBehavior {
    #[cfg_attr(rydshift, rydshift_tool::apple(identity))]
    fn clone(&self) -> Self {
        let _ = self.local;
        match self.absent {}
    }
}

impl UiPushBehavior {
    /// The value as a `UIKit.UIDynamicBehavior`, a class it descends from.
    #[cfg_attr(rydshift, rydshift_tool::apple(upcast))]
    pub fn as_ui_dynamic_behavior(&self) -> UiDynamicBehavior {
        match self.absent {}
    }

    /// The value as a `ObjectiveC.NSObject`, a class it descends from.
    #[cfg_attr(rydshift, rydshift_tool::apple(upcast))]
    pub fn as_ns_object(&self) -> NsObject {
        match self.absent {}
    }

    /// The value, where `object` is a `UIKit.UIPushBehavior`.
    #[cfg_attr(rydshift, rydshift_tool::apple(downcast))]
    pub fn downcast(object: &NsObject) -> Option<UiPushBehavior> {
        let _ = object;
        None
    }

    /// Whether `other` is the same object.
    #[cfg_attr(rydshift, rydshift_tool::apple(identical))]
    pub fn identical(&self, other: &UiPushBehavior) -> bool {
        let _ = other;
        match self.absent {}
    }
}

impl UiPushBehavior {
    /// `UIKit.UIPushBehavior.mode`.
    #[cfg_attr(rydshift, rydshift_tool::apple(property = "mode"))]
    pub fn mode(&self) -> UiPushBehaviorMode {
        match self.absent {}
    }

    /// `UIKit.UIPushBehavior.active`.
    #[cfg_attr(rydshift, rydshift_tool::apple(property = "active"))]
    pub fn active(&self) -> bool {
        match self.absent {}
    }

    /// Sets `UIKit.UIPushBehavior.active`.
    #[cfg_attr(rydshift, rydshift_tool::apple(property = "active", set))]
    pub fn set_active(&self, value: bool) {
        let _ = value;
        match self.absent {}
    }

    /// `UIKit.UIPushBehavior.angle`.
    #[cfg_attr(rydshift, rydshift_tool::apple(property = "angle"))]
    pub fn angle(&self) -> f64 {
        match self.absent {}
    }

    /// Sets `UIKit.UIPushBehavior.angle`.
    #[cfg_attr(rydshift, rydshift_tool::apple(property = "angle", set))]
    pub fn set_angle(&self, value: f64) {
        let _ = value;
        match self.absent {}
    }

    /// `UIKit.UIPushBehavior.magnitude`.
    #[cfg_attr(rydshift, rydshift_tool::apple(property = "magnitude"))]
    pub fn magnitude(&self) -> f64 {
        match self.absent {}
    }

    /// Sets `UIKit.UIPushBehavior.magnitude`.
    #[cfg_attr(rydshift, rydshift_tool::apple(property = "magnitude", set))]
    pub fn set_magnitude(&self, value: f64) {
        let _ = value;
        match self.absent {}
    }

    /// `UIKit.UIPushBehavior.pushDirection`.
    #[cfg_attr(rydshift, rydshift_tool::apple(property = "pushDirection"))]
    pub fn push_direction(&self) -> CgVector {
        match self.absent {}
    }

    /// Sets `UIKit.UIPushBehavior.pushDirection`.
    #[cfg_attr(rydshift, rydshift_tool::apple(property = "pushDirection", set))]
    pub fn set_push_direction(&self, value: CgVector) {
        let _ = value;
        match self.absent {}
    }

    /// `UIKit.UIPushBehavior.setAngle(_:magnitude:)`.
    #[cfg_attr(rydshift, rydshift_tool::apple(method = "setAngle(_:magnitude:)"))]
    pub fn set_angle_magnitude(&self, angle: f64, magnitude: f64) {
        let _ = (angle, magnitude);
        match self.absent {}
    }
}

impl UiPushBehavior {
    /// `UIKit.UIPushBehavior.init()`.
    #[cfg_attr(rydshift, rydshift_tool::apple(init = "init()"))]
    pub fn new(main: MainThread) -> UiPushBehavior {
        main.never()
    }
}

/// `UIKit.UIPushBehavior.Mode`.
#[cfg_attr(rydshift, rydshift_tool::apple(cases = "UIKit.UIPushBehavior.Mode"))]
#[derive(Clone, Copy, PartialEq, Eq, Hash, Debug)]
pub enum UiPushBehaviorMode {
    #[cfg_attr(rydshift, rydshift_tool::apple(case = "continuous"))]
    Continuous,
    #[cfg_attr(rydshift, rydshift_tool::apple(case = "instantaneous"))]
    Instantaneous,
}

/// `UIKit.UIRectCorner`.
#[cfg_attr(rydshift, rydshift_tool::apple(structure = "UIKit.UIRectCorner"))]
pub struct UiRectCorner {
    pub(crate) absent: Absent,
}

impl Clone for UiRectCorner {
    #[cfg_attr(rydshift, rydshift_tool::apple(identity))]
    fn clone(&self) -> Self {
        match self.absent {}
    }
}

impl UiRectCorner {
    /// `UIKit.UIRectCorner.topLeft`.
    #[cfg_attr(rydshift, rydshift_tool::apple(static_property = "topLeft"))]
    pub fn top_left(platform: Platform) -> UiRectCorner {
        platform.never()
    }

    /// `UIKit.UIRectCorner.topRight`.
    #[cfg_attr(rydshift, rydshift_tool::apple(static_property = "topRight"))]
    pub fn top_right(platform: Platform) -> UiRectCorner {
        platform.never()
    }

    /// `UIKit.UIRectCorner.bottomLeft`.
    #[cfg_attr(rydshift, rydshift_tool::apple(static_property = "bottomLeft"))]
    pub fn bottom_left(platform: Platform) -> UiRectCorner {
        platform.never()
    }

    /// `UIKit.UIRectCorner.bottomRight`.
    #[cfg_attr(rydshift, rydshift_tool::apple(static_property = "bottomRight"))]
    pub fn bottom_right(platform: Platform) -> UiRectCorner {
        platform.never()
    }

    /// `UIKit.UIRectCorner.allCorners`.
    #[cfg_attr(rydshift, rydshift_tool::apple(static_property = "allCorners"))]
    pub fn all_corners(platform: Platform) -> UiRectCorner {
        platform.never()
    }
}
