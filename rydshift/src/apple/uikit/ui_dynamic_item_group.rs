// UIKit, the interface of iOS and Mac Catalyst.
//
// Written by `tooling/apple/` from the symbol graphs of Xcode build 17F42's SDKs:
// `pixi run generate:apple` writes it again; never edit it.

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
#[cfg_attr(rydshift, rydshift_tool::apple(structure = "UIKit.UIEdgeInsets"))]
pub struct UiEdgeInsets {
    pub(crate) absent: Absent,
}

impl Clone for UiEdgeInsets {
    #[cfg_attr(rydshift, rydshift_tool::apple(identity))]
    fn clone(&self) -> Self {
        match self.absent {}
    }
}

impl UiEdgeInsets {
    /// `UIKit.UIEdgeInsets.init()`.
    #[cfg_attr(rydshift, rydshift_tool::apple(init = "init()"))]
    pub fn new(platform: Platform) -> UiEdgeInsets {
        platform.never()
    }

    /// `UIKit.UIEdgeInsets.top`.
    #[cfg_attr(rydshift, rydshift_tool::apple(property = "top"))]
    pub fn top(&self) -> f64 {
        match self.absent {}
    }

    /// Sets `UIKit.UIEdgeInsets.top`.
    #[cfg_attr(rydshift, rydshift_tool::apple(property = "top", set))]
    pub fn set_top(&mut self, value: f64) {
        let _ = value;
        match self.absent {}
    }

    /// `UIKit.UIEdgeInsets.left`.
    #[cfg_attr(rydshift, rydshift_tool::apple(property = "left"))]
    pub fn left(&self) -> f64 {
        match self.absent {}
    }

    /// Sets `UIKit.UIEdgeInsets.left`.
    #[cfg_attr(rydshift, rydshift_tool::apple(property = "left", set))]
    pub fn set_left(&mut self, value: f64) {
        let _ = value;
        match self.absent {}
    }

    /// `UIKit.UIEdgeInsets.bottom`.
    #[cfg_attr(rydshift, rydshift_tool::apple(property = "bottom"))]
    pub fn bottom(&self) -> f64 {
        match self.absent {}
    }

    /// Sets `UIKit.UIEdgeInsets.bottom`.
    #[cfg_attr(rydshift, rydshift_tool::apple(property = "bottom", set))]
    pub fn set_bottom(&mut self, value: f64) {
        let _ = value;
        match self.absent {}
    }

    /// `UIKit.UIEdgeInsets.right`.
    #[cfg_attr(rydshift, rydshift_tool::apple(property = "right"))]
    pub fn right(&self) -> f64 {
        match self.absent {}
    }

    /// Sets `UIKit.UIEdgeInsets.right`.
    #[cfg_attr(rydshift, rydshift_tool::apple(property = "right", set))]
    pub fn set_right(&mut self, value: f64) {
        let _ = value;
        match self.absent {}
    }

    /// `UIKit.UIEdgeInsets.zero`.
    #[cfg_attr(rydshift, rydshift_tool::apple(static_property = "zero"))]
    pub fn zero(platform: Platform) -> UiEdgeInsets {
        platform.never()
    }
}

/// `UIKit.UIEditMenuArrowDirection`.
#[cfg_attr(
    rydshift,
    rydshift_tool::apple(cases = "UIKit.UIEditMenuArrowDirection")
)]
#[derive(Clone, Copy, PartialEq, Eq, Hash, Debug)]
pub enum UiEditMenuArrowDirection {
    #[cfg_attr(rydshift, rydshift_tool::apple(case = "automatic"))]
    Automatic,
    #[cfg_attr(rydshift, rydshift_tool::apple(case = "up"))]
    Up,
    #[cfg_attr(rydshift, rydshift_tool::apple(case = "down"))]
    Down,
    #[cfg_attr(rydshift, rydshift_tool::apple(case = "left"))]
    Left,
    #[cfg_attr(rydshift, rydshift_tool::apple(case = "right"))]
    Right,
}
