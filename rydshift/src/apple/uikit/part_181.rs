// UIKit, the interface of iOS and Mac Catalyst.
//
// Written by `tooling/apple/` from the symbol graphs of Xcode build 17F42's SDKs:
// `pixi run generate:apple` writes it again; never edit it.

impl UiDynamicItemBehavior {
    /// `UIKit.UIDynamicItemBehavior.init(items:)`.
    #[cfg_attr(rydshift, rydshift_tool::apple(init = "init(items:)"))]
    pub fn with_items(main: MainThread, items: &[&AnyUiDynamicItem]) -> UiDynamicItemBehavior {
        let _ = items;
        main.never()
    }

    /// `UIKit.UIDynamicItemBehavior.addItem(_:)`.
    #[cfg_attr(rydshift, rydshift_tool::apple(method = "addItem(_:)"))]
    pub fn add_item(&self, item: &AnyUiDynamicItem) {
        let _ = item;
        match self.absent {}
    }

    /// `UIKit.UIDynamicItemBehavior.removeItem(_:)`.
    #[cfg_attr(rydshift, rydshift_tool::apple(method = "removeItem(_:)"))]
    pub fn remove_item(&self, item: &AnyUiDynamicItem) {
        let _ = item;
        match self.absent {}
    }

    /// `UIKit.UIDynamicItemBehavior.items`.
    #[cfg_attr(rydshift, rydshift_tool::apple(property = "items"))]
    pub fn items(&self) -> Vec<AnyUiDynamicItem> {
        match self.absent {}
    }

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
}

impl UiDynamicItemBehavior {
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
}

impl UiDynamicItemBehavior {
    /// `UIKit.UIDynamicItemBehavior.addLinearVelocity(_:for:)`.
    #[cfg_attr(rydshift, rydshift_tool::apple(method = "addLinearVelocity(_:for:)"))]
    pub fn add_linear_velocity(&self, velocity: CgPoint, item: &AnyUiDynamicItem) {
        let _ = (velocity, item);
        match self.absent {}
    }

    /// `UIKit.UIDynamicItemBehavior.linearVelocity(for:)`.
    #[cfg_attr(rydshift, rydshift_tool::apple(method = "linearVelocity(for:)"))]
    pub fn linear_velocity(&self, item: &AnyUiDynamicItem) -> CgPoint {
        let _ = item;
        match self.absent {}
    }

    /// `UIKit.UIDynamicItemBehavior.addAngularVelocity(_:for:)`.
    #[cfg_attr(rydshift, rydshift_tool::apple(method = "addAngularVelocity(_:for:)"))]
    pub fn add_angular_velocity(&self, velocity: f64, item: &AnyUiDynamicItem) {
        let _ = (velocity, item);
        match self.absent {}
    }

    /// `UIKit.UIDynamicItemBehavior.angularVelocity(for:)`.
    #[cfg_attr(rydshift, rydshift_tool::apple(method = "angularVelocity(for:)"))]
    pub fn angular_velocity(&self, item: &AnyUiDynamicItem) -> f64 {
        let _ = item;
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
    rydshift_tool::apple(raw = "UIKit.UIDynamicItemCollisionBoundsType")
)]
#[derive(Clone, Copy, PartialEq, Eq, Hash, Debug)]
pub struct UiDynamicItemCollisionBoundsType(pub usize);

impl UiDynamicItemCollisionBoundsType {
    /// `UIKit.UIDynamicItemCollisionBoundsType.rectangle`.
    pub const RECTANGLE: UiDynamicItemCollisionBoundsType = UiDynamicItemCollisionBoundsType(0);

    /// `UIKit.UIDynamicItemCollisionBoundsType.ellipse`.
    pub const ELLIPSE: UiDynamicItemCollisionBoundsType = UiDynamicItemCollisionBoundsType(1);

    /// `UIKit.UIDynamicItemCollisionBoundsType.path`.
    pub const PATH: UiDynamicItemCollisionBoundsType = UiDynamicItemCollisionBoundsType(2);
}
