// UIKit, the interface of iOS and Mac Catalyst.
//
// Written by `tooling/apple/` from the symbol graphs of Xcode build 17F42's SDKs:
// `pixi run generate:apple` writes it again; never edit it.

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

/// `UIKit.UIDynamicItemGroup`.
#[cfg_attr(
    rydshift,
    rydshift_tool::apple(class = "UIKit.UIDynamicItemGroup", main_actor)
)]
pub struct UiDynamicItemGroup {
    pub(crate) absent: Absent,
    /// Keeps the value on the main thread, which made it.
    local: PhantomData<*const ()>,
}

impl Clone for UiDynamicItemGroup {
    #[cfg_attr(rydshift, rydshift_tool::apple(identity))]
    fn clone(&self) -> Self {
        let _ = self.local;
        match self.absent {}
    }
}

impl UiDynamicItemGroup {
    /// The value as a `ObjectiveC.NSObject`, a class it descends from.
    #[cfg_attr(rydshift, rydshift_tool::apple(upcast))]
    pub fn as_ns_object(&self) -> NsObject {
        match self.absent {}
    }

    /// The value, where `object` is a `UIKit.UIDynamicItemGroup`.
    #[cfg_attr(rydshift, rydshift_tool::apple(downcast))]
    pub fn downcast(object: &NsObject) -> Option<UiDynamicItemGroup> {
        let _ = object;
        None
    }

    /// Whether `other` is the same object.
    #[cfg_attr(rydshift, rydshift_tool::apple(identical))]
    pub fn identical(&self, other: &UiDynamicItemGroup) -> bool {
        let _ = other;
        match self.absent {}
    }
}

impl UiDynamicItemGroup {
    /// `UIKit.UIDynamicItemGroup.init(items:)`.
    #[cfg_attr(rydshift, rydshift_tool::apple(init = "init(items:)"))]
    pub fn with_items(main: MainThread, items: &[&AnyUiDynamicItem]) -> UiDynamicItemGroup {
        let _ = items;
        main.never()
    }

    /// `UIKit.UIDynamicItemGroup.items`.
    #[cfg_attr(rydshift, rydshift_tool::apple(property = "items"))]
    pub fn items(&self) -> Vec<AnyUiDynamicItem> {
        match self.absent {}
    }

    /// `UIKit.UIDynamicItemGroup.init()`.
    #[cfg_attr(rydshift, rydshift_tool::apple(init = "init()"))]
    pub fn new(main: MainThread) -> UiDynamicItemGroup {
        main.never()
    }

    /// `UIKit.UIDynamicItemGroup.center`.
    #[cfg_attr(rydshift, rydshift_tool::apple(property = "center"))]
    pub fn center(&self) -> CgPoint {
        match self.absent {}
    }

    /// Sets `UIKit.UIDynamicItemGroup.center`.
    #[cfg_attr(rydshift, rydshift_tool::apple(property = "center", set))]
    pub fn set_center(&self, value: CgPoint) {
        let _ = value;
        match self.absent {}
    }

    /// `UIKit.UIDynamicItemGroup.bounds`.
    #[cfg_attr(rydshift, rydshift_tool::apple(property = "bounds"))]
    pub fn bounds(&self) -> CgRect {
        match self.absent {}
    }

    /// `UIKit.UIDynamicItemGroup.transform`.
    #[cfg_attr(rydshift, rydshift_tool::apple(property = "transform"))]
    pub fn transform(&self) -> CgAffineTransform {
        match self.absent {}
    }

    /// Sets `UIKit.UIDynamicItemGroup.transform`.
    #[cfg_attr(rydshift, rydshift_tool::apple(property = "transform", set))]
    pub fn set_transform(&self, value: CgAffineTransform) {
        let _ = value;
        match self.absent {}
    }

    /// `UIKit.UIDynamicItemGroup.collisionBoundsType`.
    #[cfg_attr(rydshift, rydshift_tool::apple(property = "collisionBoundsType"))]
    pub fn collision_bounds_type(&self) -> UiDynamicItemCollisionBoundsType {
        match self.absent {}
    }

    /// `UIKit.UIDynamicItemGroup.collisionBoundingPath`.
    #[cfg_attr(rydshift, rydshift_tool::apple(property = "collisionBoundingPath"))]
    pub fn collision_bounding_path(&self) -> UiBezierPath {
        match self.absent {}
    }
}

/// `UIKit.UIEdgeInsets`.
#[cfg_attr(rydshift, rydshift_tool::apple(record = "UIKit.UIEdgeInsets"))]
#[derive(Clone, Copy, PartialEq, Debug)]
pub struct UiEdgeInsets {
    #[cfg_attr(rydshift, rydshift_tool::apple(member = "top"))]
    pub top: f64,
    #[cfg_attr(rydshift, rydshift_tool::apple(member = "left"))]
    pub left: f64,
    #[cfg_attr(rydshift, rydshift_tool::apple(member = "bottom"))]
    pub bottom: f64,
    #[cfg_attr(rydshift, rydshift_tool::apple(member = "right"))]
    pub right: f64,
}

impl UiEdgeInsets {
    /// `UIKit.UIEdgeInsets.init()`.
    #[cfg_attr(rydshift, rydshift_tool::apple(init = "init()"))]
    pub fn new(platform: Platform) -> UiEdgeInsets {
        platform.never()
    }

    /// `UIKit.UIEdgeInsets.zero`.
    #[cfg_attr(rydshift, rydshift_tool::apple(static_property = "zero"))]
    pub fn zero(platform: Platform) -> UiEdgeInsets {
        platform.never()
    }
}

/// `UIKit.UIEditMenuArrowDirection`.
#[cfg_attr(rydshift, rydshift_tool::apple(raw = "UIKit.UIEditMenuArrowDirection"))]
#[derive(Clone, Copy, PartialEq, Eq, Hash, Debug)]
pub struct UiEditMenuArrowDirection(pub isize);

impl UiEditMenuArrowDirection {
    /// `UIKit.UIEditMenuArrowDirection.automatic`.
    pub const AUTOMATIC: UiEditMenuArrowDirection = UiEditMenuArrowDirection(0);

    /// `UIKit.UIEditMenuArrowDirection.up`.
    pub const UP: UiEditMenuArrowDirection = UiEditMenuArrowDirection(1);

    /// `UIKit.UIEditMenuArrowDirection.down`.
    pub const DOWN: UiEditMenuArrowDirection = UiEditMenuArrowDirection(2);

    /// `UIKit.UIEditMenuArrowDirection.left`.
    pub const LEFT: UiEditMenuArrowDirection = UiEditMenuArrowDirection(3);

    /// `UIKit.UIEditMenuArrowDirection.right`.
    pub const RIGHT: UiEditMenuArrowDirection = UiEditMenuArrowDirection(4);
}
