// UIKit, the interface of iOS and Mac Catalyst.
//
// Written by `tooling/apple/` from the symbol graphs of Xcode build 17F42's SDKs:
// `pixi run generate:apple` writes it again; never edit it.

impl UiGraphicsRendererContext {
    /// `UIKit.UIGraphicsRendererContext.cgContext`.
    #[cfg_attr(rydshift, rydshift_tool::apple(property = "cgContext"))]
    pub fn cg_context(&self) -> CgContext {
        match self.absent {}
    }

    /// `UIKit.UIGraphicsRendererContext.format`.
    #[cfg_attr(rydshift, rydshift_tool::apple(property = "format"))]
    pub fn format(&self) -> UiGraphicsRendererFormat {
        match self.absent {}
    }

    /// `UIKit.UIGraphicsRendererContext.fill(_:)`.
    #[cfg_attr(rydshift, rydshift_tool::apple(method = "fill(_:)"))]
    pub fn fill(&self, rect: CgRect) {
        let _ = rect;
        match self.absent {}
    }

    /// `UIKit.UIGraphicsRendererContext.fill(_:blendMode:)`.
    #[cfg_attr(rydshift, rydshift_tool::apple(method = "fill(_:blendMode:)"))]
    pub fn fill_blend_mode(&self, rect: CgRect, blend_mode: CgBlendMode) {
        let _ = (rect, blend_mode);
        match self.absent {}
    }

    /// `UIKit.UIGraphicsRendererContext.stroke(_:)`.
    #[cfg_attr(rydshift, rydshift_tool::apple(method = "stroke(_:)"))]
    pub fn stroke(&self, rect: CgRect) {
        let _ = rect;
        match self.absent {}
    }

    /// `UIKit.UIGraphicsRendererContext.stroke(_:blendMode:)`.
    #[cfg_attr(rydshift, rydshift_tool::apple(method = "stroke(_:blendMode:)"))]
    pub fn stroke_blend_mode(&self, rect: CgRect, blend_mode: CgBlendMode) {
        let _ = (rect, blend_mode);
        match self.absent {}
    }

    /// `UIKit.UIGraphicsRendererContext.clip(to:)`.
    #[cfg_attr(rydshift, rydshift_tool::apple(method = "clip(to:)"))]
    pub fn clip(&self, rect: CgRect) {
        let _ = rect;
        match self.absent {}
    }

    /// `UIKit.UIGraphicsRendererContext.init()`.
    #[cfg_attr(rydshift, rydshift_tool::apple(init = "init()"))]
    pub fn new(platform: Platform) -> UiGraphicsRendererContext {
        platform.never()
    }
}

/// `UIKit.UIGraphicsRendererFormat`.
#[cfg_attr(
    rydshift,
    rydshift_tool::apple(class = "UIKit.UIGraphicsRendererFormat")
)]
pub struct UiGraphicsRendererFormat {
    pub(crate) absent: Absent,
}

impl Clone for UiGraphicsRendererFormat {
    #[cfg_attr(rydshift, rydshift_tool::apple(identity))]
    fn clone(&self) -> Self {
        match self.absent {}
    }
}

impl UiGraphicsRendererFormat {
    /// The value as a `ObjectiveC.NSObject`, a class it descends from.
    #[cfg_attr(rydshift, rydshift_tool::apple(upcast))]
    pub fn as_ns_object(&self) -> NsObject {
        match self.absent {}
    }

    /// The value, where `object` is a `UIKit.UIGraphicsRendererFormat`.
    #[cfg_attr(rydshift, rydshift_tool::apple(downcast))]
    pub fn downcast(object: &NsObject) -> Option<UiGraphicsRendererFormat> {
        let _ = object;
        None
    }

    /// Whether `other` is the same object.
    #[cfg_attr(rydshift, rydshift_tool::apple(identical))]
    pub fn identical(&self, other: &UiGraphicsRendererFormat) -> bool {
        let _ = other;
        match self.absent {}
    }
}

impl UiGraphicsRendererFormat {
    /// `UIKit.UIGraphicsRendererFormat.default()`.
    #[cfg_attr(rydshift, rydshift_tool::apple(static_method = "default()"))]
    pub fn default(platform: Platform) -> UiGraphicsRendererFormat {
        platform.never()
    }

    /// `UIKit.UIGraphicsRendererFormat.preferred()`.
    #[cfg_attr(rydshift, rydshift_tool::apple(static_method = "preferred()"))]
    pub fn preferred(platform: Platform) -> UiGraphicsRendererFormat {
        platform.never()
    }

    /// `UIKit.UIGraphicsRendererFormat.bounds`.
    #[cfg_attr(rydshift, rydshift_tool::apple(property = "bounds"))]
    pub fn bounds(&self) -> CgRect {
        match self.absent {}
    }

    /// `UIKit.UIGraphicsRendererFormat.init()`.
    #[cfg_attr(rydshift, rydshift_tool::apple(init = "init()"))]
    pub fn new(platform: Platform) -> UiGraphicsRendererFormat {
        platform.never()
    }
}

/// `UIKit.UIGravityBehavior`.
#[cfg_attr(
    rydshift,
    rydshift_tool::apple(class = "UIKit.UIGravityBehavior", main_actor)
)]
pub struct UiGravityBehavior {
    pub(crate) absent: Absent,
    /// Keeps the value on the main thread, which made it.
    local: PhantomData<*const ()>,
}

impl Clone for UiGravityBehavior {
    #[cfg_attr(rydshift, rydshift_tool::apple(identity))]
    fn clone(&self) -> Self {
        let _ = self.local;
        match self.absent {}
    }
}

impl UiGravityBehavior {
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

    /// The value, where `object` is a `UIKit.UIGravityBehavior`.
    #[cfg_attr(rydshift, rydshift_tool::apple(downcast))]
    pub fn downcast(object: &NsObject) -> Option<UiGravityBehavior> {
        let _ = object;
        None
    }

    /// Whether `other` is the same object.
    #[cfg_attr(rydshift, rydshift_tool::apple(identical))]
    pub fn identical(&self, other: &UiGravityBehavior) -> bool {
        let _ = other;
        match self.absent {}
    }
}

impl UiGravityBehavior {
    /// `UIKit.UIGravityBehavior.gravityDirection`.
    #[cfg_attr(rydshift, rydshift_tool::apple(property = "gravityDirection"))]
    pub fn gravity_direction(&self) -> CgVector {
        match self.absent {}
    }

    /// Sets `UIKit.UIGravityBehavior.gravityDirection`.
    #[cfg_attr(rydshift, rydshift_tool::apple(property = "gravityDirection", set))]
    pub fn set_gravity_direction(&self, value: CgVector) {
        let _ = value;
        match self.absent {}
    }

    /// `UIKit.UIGravityBehavior.angle`.
    #[cfg_attr(rydshift, rydshift_tool::apple(property = "angle"))]
    pub fn angle(&self) -> f64 {
        match self.absent {}
    }

    /// Sets `UIKit.UIGravityBehavior.angle`.
    #[cfg_attr(rydshift, rydshift_tool::apple(property = "angle", set))]
    pub fn set_angle(&self, value: f64) {
        let _ = value;
        match self.absent {}
    }

    /// `UIKit.UIGravityBehavior.magnitude`.
    #[cfg_attr(rydshift, rydshift_tool::apple(property = "magnitude"))]
    pub fn magnitude(&self) -> f64 {
        match self.absent {}
    }

    /// Sets `UIKit.UIGravityBehavior.magnitude`.
    #[cfg_attr(rydshift, rydshift_tool::apple(property = "magnitude", set))]
    pub fn set_magnitude(&self, value: f64) {
        let _ = value;
        match self.absent {}
    }

    /// `UIKit.UIGravityBehavior.setAngle(_:magnitude:)`.
    #[cfg_attr(rydshift, rydshift_tool::apple(method = "setAngle(_:magnitude:)"))]
    pub fn set_angle_magnitude(&self, angle: f64, magnitude: f64) {
        let _ = (angle, magnitude);
        match self.absent {}
    }

    /// `UIKit.UIGravityBehavior.init()`.
    #[cfg_attr(rydshift, rydshift_tool::apple(init = "init()"))]
    pub fn new(main: MainThread) -> UiGravityBehavior {
        main.never()
    }
}
