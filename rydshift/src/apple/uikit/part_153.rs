// UIKit, the interface of iOS and Mac Catalyst.
//
// Written by `tooling/apple/` from the symbol graphs of Xcode build 17F42's SDKs:
// `pixi run generate:apple` writes it again; never edit it.

impl UiDynamicBehavior {
    /// `UIKit.UIDynamicBehavior.addChildBehavior(_:)`.
    #[cfg_attr(rydshift, rydshift_tool::apple(method = "addChildBehavior(_:)"))]
    pub fn add_child_behavior(&self, behavior: &UiDynamicBehavior) {
        let _ = behavior;
        match self.absent {}
    }

    /// `UIKit.UIDynamicBehavior.removeChildBehavior(_:)`.
    #[cfg_attr(rydshift, rydshift_tool::apple(method = "removeChildBehavior(_:)"))]
    pub fn remove_child_behavior(&self, behavior: &UiDynamicBehavior) {
        let _ = behavior;
        match self.absent {}
    }

    /// `UIKit.UIDynamicBehavior.childBehaviors`.
    #[cfg_attr(rydshift, rydshift_tool::apple(property = "childBehaviors"))]
    pub fn child_behaviors(&self) -> Vec<UiDynamicBehavior> {
        match self.absent {}
    }

    /// `UIKit.UIDynamicBehavior.willMove(to:)`.
    #[cfg_attr(rydshift, rydshift_tool::apple(method = "willMove(to:)"))]
    pub fn will_move(&self, dynamic_animator: Option<&UiDynamicAnimator>) {
        let _ = dynamic_animator;
        match self.absent {}
    }

    /// `UIKit.UIDynamicBehavior.dynamicAnimator`.
    #[cfg_attr(rydshift, rydshift_tool::apple(property = "dynamicAnimator"))]
    pub fn dynamic_animator(&self) -> Option<UiDynamicAnimator> {
        match self.absent {}
    }

    /// `UIKit.UIDynamicBehavior.init()`.
    #[cfg_attr(rydshift, rydshift_tool::apple(init = "init()"))]
    pub fn new(main: MainThread) -> UiDynamicBehavior {
        main.never()
    }
}

/// `UIKit.UIDynamicItemBehavior`.
#[cfg_attr(
    rydshift,
    rydshift_tool::apple(class = "UIKit.UIDynamicItemBehavior", main_actor)
)]
pub struct UiDynamicItemBehavior {
    pub(crate) absent: Absent,
    /// Keeps the value on the main thread, which made it.
    local: PhantomData<*const ()>,
}

impl Clone for UiDynamicItemBehavior {
    #[cfg_attr(rydshift, rydshift_tool::apple(identity))]
    fn clone(&self) -> Self {
        let _ = self.local;
        match self.absent {}
    }
}

impl UiDynamicItemBehavior {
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

    /// The value, where `object` is a `UIKit.UIDynamicItemBehavior`.
    #[cfg_attr(rydshift, rydshift_tool::apple(downcast))]
    pub fn downcast(object: &NsObject) -> Option<UiDynamicItemBehavior> {
        let _ = object;
        None
    }

    /// Whether `other` is the same object.
    #[cfg_attr(rydshift, rydshift_tool::apple(identical))]
    pub fn identical(&self, other: &UiDynamicItemBehavior) -> bool {
        let _ = other;
        match self.absent {}
    }
}

impl UiDynamicItemBehavior {
    /// `UIKit.UIDynamicItemBehavior.elasticity`.
    #[cfg_attr(rydshift, rydshift_tool::apple(property = "elasticity"))]
    pub fn elasticity(&self) -> f64 {
        match self.absent {}
    }

    /// Sets `UIKit.UIDynamicItemBehavior.elasticity`.
    #[cfg_attr(rydshift, rydshift_tool::apple(property = "elasticity", set))]
    pub fn set_elasticity(&self, value: f64) {
        let _ = value;
        match self.absent {}
    }

    /// `UIKit.UIDynamicItemBehavior.friction`.
    #[cfg_attr(rydshift, rydshift_tool::apple(property = "friction"))]
    pub fn friction(&self) -> f64 {
        match self.absent {}
    }

    /// Sets `UIKit.UIDynamicItemBehavior.friction`.
    #[cfg_attr(rydshift, rydshift_tool::apple(property = "friction", set))]
    pub fn set_friction(&self, value: f64) {
        let _ = value;
        match self.absent {}
    }

    /// `UIKit.UIDynamicItemBehavior.density`.
    #[cfg_attr(rydshift, rydshift_tool::apple(property = "density"))]
    pub fn density(&self) -> f64 {
        match self.absent {}
    }

    /// Sets `UIKit.UIDynamicItemBehavior.density`.
    #[cfg_attr(rydshift, rydshift_tool::apple(property = "density", set))]
    pub fn set_density(&self, value: f64) {
        let _ = value;
        match self.absent {}
    }

    /// `UIKit.UIDynamicItemBehavior.resistance`.
    #[cfg_attr(rydshift, rydshift_tool::apple(property = "resistance"))]
    pub fn resistance(&self) -> f64 {
        match self.absent {}
    }

    /// Sets `UIKit.UIDynamicItemBehavior.resistance`.
    #[cfg_attr(rydshift, rydshift_tool::apple(property = "resistance", set))]
    pub fn set_resistance(&self, value: f64) {
        let _ = value;
        match self.absent {}
    }

    /// `UIKit.UIDynamicItemBehavior.angularResistance`.
    #[cfg_attr(rydshift, rydshift_tool::apple(property = "angularResistance"))]
    pub fn angular_resistance(&self) -> f64 {
        match self.absent {}
    }

    /// Sets `UIKit.UIDynamicItemBehavior.angularResistance`.
    #[cfg_attr(rydshift, rydshift_tool::apple(property = "angularResistance", set))]
    pub fn set_angular_resistance(&self, value: f64) {
        let _ = value;
        match self.absent {}
    }
}

impl UiDynamicItemBehavior {
    /// `UIKit.UIDynamicItemBehavior.charge`.
    #[cfg_attr(rydshift, rydshift_tool::apple(property = "charge"))]
    pub fn charge(&self) -> f64 {
        match self.absent {}
    }

    /// Sets `UIKit.UIDynamicItemBehavior.charge`.
    #[cfg_attr(rydshift, rydshift_tool::apple(property = "charge", set))]
    pub fn set_charge(&self, value: f64) {
        let _ = value;
        match self.absent {}
    }

    /// `UIKit.UIDynamicItemBehavior.isAnchored`.
    #[cfg_attr(rydshift, rydshift_tool::apple(property = "isAnchored"))]
    pub fn is_anchored(&self) -> bool {
        match self.absent {}
    }

    /// Sets `UIKit.UIDynamicItemBehavior.isAnchored`.
    #[cfg_attr(rydshift, rydshift_tool::apple(property = "isAnchored", set))]
    pub fn set_is_anchored(&self, value: bool) {
        let _ = value;
        match self.absent {}
    }

    /// `UIKit.UIDynamicItemBehavior.allowsRotation`.
    #[cfg_attr(rydshift, rydshift_tool::apple(property = "allowsRotation"))]
    pub fn allows_rotation(&self) -> bool {
        match self.absent {}
    }

    /// Sets `UIKit.UIDynamicItemBehavior.allowsRotation`.
    #[cfg_attr(rydshift, rydshift_tool::apple(property = "allowsRotation", set))]
    pub fn set_allows_rotation(&self, value: bool) {
        let _ = value;
        match self.absent {}
    }

    /// `UIKit.UIDynamicItemBehavior.init()`.
    #[cfg_attr(rydshift, rydshift_tool::apple(init = "init()"))]
    pub fn new(main: MainThread) -> UiDynamicItemBehavior {
        main.never()
    }
}

/// `UIKit.UIDynamicItemCollisionBoundsType`.
#[cfg_attr(
    rydshift,
    rydshift_tool::apple(cases = "UIKit.UIDynamicItemCollisionBoundsType")
)]
#[derive(Clone, Copy, PartialEq, Eq, Hash, Debug)]
pub enum UiDynamicItemCollisionBoundsType {
    #[cfg_attr(rydshift, rydshift_tool::apple(case = "rectangle"))]
    Rectangle,
    #[cfg_attr(rydshift, rydshift_tool::apple(case = "ellipse"))]
    Ellipse,
    #[cfg_attr(rydshift, rydshift_tool::apple(case = "path"))]
    Path,
}
