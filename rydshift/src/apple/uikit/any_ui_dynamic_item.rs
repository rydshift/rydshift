// UIKit, the interface of iOS and Mac Catalyst.
//
// Written by `tooling/apple/` from the symbol graphs of Xcode build 17F42's SDKs:
// `pixi run generate:apple` writes it again; never edit it.

/// `any UIKit.UIDynamicItem`.
#[cfg_attr(
    rydshift,
    rydshift_tool::apple(protocol = "UIKit.UIDynamicItem", main_actor)
)]
pub struct AnyUiDynamicItem {
    pub(crate) absent: Absent,
    /// Keeps the value on the main thread, which made it.
    local: PhantomData<*const ()>,
}

impl Clone for AnyUiDynamicItem {
    #[cfg_attr(rydshift, rydshift_tool::apple(identity))]
    fn clone(&self) -> Self {
        let _ = self.local;
        match self.absent {}
    }
}

impl AnyUiDynamicItem {
    /// Whether `other` is the same object.
    #[cfg_attr(rydshift, rydshift_tool::apple(identical))]
    pub fn identical(&self, other: &AnyUiDynamicItem) -> bool {
        let _ = other;
        match self.absent {}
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
