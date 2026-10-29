// UIKit, the interface of iOS and Mac Catalyst.
//
// Written by `tooling/apple/` from the symbol graphs of Xcode build 17F42's SDKs:
// `pixi run generate:apple` writes it again; never edit it.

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
    /// `UIKit.UIGravityBehavior.init(items:)`.
    #[cfg_attr(rydshift, rydshift_tool::apple(init = "init(items:)"))]
    pub fn with_items(main: MainThread, items: &[&AnyUiDynamicItem]) -> UiGravityBehavior {
        let _ = items;
        main.never()
    }

    /// `UIKit.UIGravityBehavior.addItem(_:)`.
    #[cfg_attr(rydshift, rydshift_tool::apple(method = "addItem(_:)"))]
    pub fn add_item(&self, item: &AnyUiDynamicItem) {
        let _ = item;
        match self.absent {}
    }

    /// `UIKit.UIGravityBehavior.removeItem(_:)`.
    #[cfg_attr(rydshift, rydshift_tool::apple(method = "removeItem(_:)"))]
    pub fn remove_item(&self, item: &AnyUiDynamicItem) {
        let _ = item;
        match self.absent {}
    }

    /// `UIKit.UIGravityBehavior.items`.
    #[cfg_attr(rydshift, rydshift_tool::apple(property = "items"))]
    pub fn items(&self) -> Vec<AnyUiDynamicItem> {
        match self.absent {}
    }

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
}

impl UiGravityBehavior {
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

/// `UIKit.UIGuidedAccessAccessibilityFeature`.
#[cfg_attr(
    rydshift,
    rydshift_tool::apple(raw = "UIKit.UIGuidedAccessAccessibilityFeature", options)
)]
#[derive(Clone, Copy, PartialEq, Eq, Hash, Debug)]
pub struct UiGuidedAccessAccessibilityFeature(pub usize);

impl std::ops::BitOr for UiGuidedAccessAccessibilityFeature {
    type Output = UiGuidedAccessAccessibilityFeature;

    fn bitor(
        self,
        other: UiGuidedAccessAccessibilityFeature,
    ) -> UiGuidedAccessAccessibilityFeature {
        UiGuidedAccessAccessibilityFeature(self.0 | other.0)
    }
}

impl UiGuidedAccessAccessibilityFeature {
    /// `UIKit.UIGuidedAccessAccessibilityFeature.voiceOver`.
    pub const VOICE_OVER: UiGuidedAccessAccessibilityFeature =
        UiGuidedAccessAccessibilityFeature(1);

    /// `UIKit.UIGuidedAccessAccessibilityFeature.zoom`.
    pub const ZOOM: UiGuidedAccessAccessibilityFeature = UiGuidedAccessAccessibilityFeature(2);

    /// `UIKit.UIGuidedAccessAccessibilityFeature.assistiveTouch`.
    pub const ASSISTIVE_TOUCH: UiGuidedAccessAccessibilityFeature =
        UiGuidedAccessAccessibilityFeature(4);

    /// `UIKit.UIGuidedAccessAccessibilityFeature.invertColors`.
    pub const INVERT_COLORS: UiGuidedAccessAccessibilityFeature =
        UiGuidedAccessAccessibilityFeature(8);

    /// `UIKit.UIGuidedAccessAccessibilityFeature.grayscaleDisplay`.
    pub const GRAYSCALE_DISPLAY: UiGuidedAccessAccessibilityFeature =
        UiGuidedAccessAccessibilityFeature(16);
}

/// `any UIKit.UIGuidedAccessRestrictionDelegate`.
#[cfg_attr(
    rydshift,
    rydshift_tool::apple(protocol = "UIKit.UIGuidedAccessRestrictionDelegate", main_actor)
)]
pub struct AnyUiGuidedAccessRestrictionDelegate {
    pub(crate) absent: Absent,
    /// Keeps the value on the main thread, which made it.
    local: PhantomData<*const ()>,
}

impl Clone for AnyUiGuidedAccessRestrictionDelegate {
    #[cfg_attr(rydshift, rydshift_tool::apple(identity))]
    fn clone(&self) -> Self {
        let _ = self.local;
        match self.absent {}
    }
}

impl AnyUiGuidedAccessRestrictionDelegate {
    /// Whether `other` is the same object.
    #[cfg_attr(rydshift, rydshift_tool::apple(identical))]
    pub fn identical(&self, other: &AnyUiGuidedAccessRestrictionDelegate) -> bool {
        let _ = other;
        match self.absent {}
    }
}

/// `UIKit.UIHoverAutomaticEffect`.
#[cfg_attr(
    rydshift,
    rydshift_tool::apple(structure = "UIKit.UIHoverAutomaticEffect")
)]
pub struct UiHoverAutomaticEffect {
    pub(crate) absent: Absent,
}

impl Clone for UiHoverAutomaticEffect {
    #[cfg_attr(rydshift, rydshift_tool::apple(identity))]
    fn clone(&self) -> Self {
        match self.absent {}
    }
}
