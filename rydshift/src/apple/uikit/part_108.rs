// UIKit, the interface of iOS and Mac Catalyst.
//
// Written by `tooling/apple/` from the symbol graphs of Xcode build 17F42's SDKs:
// `pixi run generate:apple` writes it again; never edit it.

impl UiCollectionViewUpdateItem {
    /// `UIKit.UICollectionViewUpdateItem.indexPathBeforeUpdate`.
    #[cfg_attr(rydshift, rydshift_tool::apple(property = "indexPathBeforeUpdate"))]
    pub fn index_path_before_update(&self) -> Option<IndexPath> {
        match self.absent {}
    }

    /// `UIKit.UICollectionViewUpdateItem.indexPathAfterUpdate`.
    #[cfg_attr(rydshift, rydshift_tool::apple(property = "indexPathAfterUpdate"))]
    pub fn index_path_after_update(&self) -> Option<IndexPath> {
        match self.absent {}
    }

    /// `UIKit.UICollectionViewUpdateItem.updateAction`.
    #[cfg_attr(rydshift, rydshift_tool::apple(property = "updateAction"))]
    pub fn update_action(&self) -> UiCollectionViewUpdateItemAction {
        match self.absent {}
    }

    /// `UIKit.UICollectionViewUpdateItem.init()`.
    #[cfg_attr(rydshift, rydshift_tool::apple(init = "init()"))]
    pub fn new(main: MainThread) -> UiCollectionViewUpdateItem {
        main.never()
    }
}

/// `UIKit.UICollectionViewUpdateItem.Action`.
#[cfg_attr(
    rydshift,
    rydshift_tool::apple(cases = "UIKit.UICollectionViewUpdateItem.Action")
)]
#[derive(Clone, Copy, PartialEq, Eq, Hash, Debug)]
pub enum UiCollectionViewUpdateItemAction {
    #[cfg_attr(rydshift, rydshift_tool::apple(case = "insert"))]
    Insert,
    #[cfg_attr(rydshift, rydshift_tool::apple(case = "delete"))]
    Delete,
    #[cfg_attr(rydshift, rydshift_tool::apple(case = "reload"))]
    Reload,
    #[cfg_attr(rydshift, rydshift_tool::apple(case = "move"))]
    Move,
    #[cfg_attr(rydshift, rydshift_tool::apple(case = "none"))]
    None,
}

/// `UIKit.UICollisionBehavior`.
#[cfg_attr(
    rydshift,
    rydshift_tool::apple(class = "UIKit.UICollisionBehavior", main_actor)
)]
pub struct UiCollisionBehavior {
    pub(crate) absent: Absent,
    /// Keeps the value on the main thread, which made it.
    local: PhantomData<*const ()>,
}

impl Clone for UiCollisionBehavior {
    #[cfg_attr(rydshift, rydshift_tool::apple(identity))]
    fn clone(&self) -> Self {
        let _ = self.local;
        match self.absent {}
    }
}

impl UiCollisionBehavior {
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

    /// The value, where `object` is a `UIKit.UICollisionBehavior`.
    #[cfg_attr(rydshift, rydshift_tool::apple(downcast))]
    pub fn downcast(object: &NsObject) -> Option<UiCollisionBehavior> {
        let _ = object;
        None
    }

    /// Whether `other` is the same object.
    #[cfg_attr(rydshift, rydshift_tool::apple(identical))]
    pub fn identical(&self, other: &UiCollisionBehavior) -> bool {
        let _ = other;
        match self.absent {}
    }
}

impl UiCollisionBehavior {
    /// `UIKit.UICollisionBehavior.collisionMode`.
    #[cfg_attr(rydshift, rydshift_tool::apple(property = "collisionMode"))]
    pub fn collision_mode(&self) -> UiCollisionBehaviorMode {
        match self.absent {}
    }

    /// Sets `UIKit.UICollisionBehavior.collisionMode`.
    #[cfg_attr(rydshift, rydshift_tool::apple(property = "collisionMode", set))]
    pub fn set_collision_mode(&self, value: &UiCollisionBehaviorMode) {
        let _ = value;
        match self.absent {}
    }

    /// `UIKit.UICollisionBehavior.translatesReferenceBoundsIntoBoundary`.
    #[cfg_attr(
        rydshift,
        rydshift_tool::apple(property = "translatesReferenceBoundsIntoBoundary")
    )]
    pub fn translates_reference_bounds_into_boundary(&self) -> bool {
        match self.absent {}
    }

    /// Sets `UIKit.UICollisionBehavior.translatesReferenceBoundsIntoBoundary`.
    #[cfg_attr(
        rydshift,
        rydshift_tool::apple(property = "translatesReferenceBoundsIntoBoundary", set)
    )]
    pub fn set_translates_reference_bounds_into_boundary(&self, value: bool) {
        let _ = value;
        match self.absent {}
    }

    /// `UIKit.UICollisionBehavior.setTranslatesReferenceBoundsIntoBoundary(with:)`.
    #[cfg_attr(
        rydshift,
        rydshift_tool::apple(method = "setTranslatesReferenceBoundsIntoBoundary(with:)")
    )]
    pub fn set_translates_reference_bounds_into_boundary_with(&self, insets: &UiEdgeInsets) {
        let _ = insets;
        match self.absent {}
    }

    /// `UIKit.UICollisionBehavior.removeAllBoundaries()`.
    #[cfg_attr(rydshift, rydshift_tool::apple(method = "removeAllBoundaries()"))]
    pub fn remove_all_boundaries(&self) {
        match self.absent {}
    }

    /// `UIKit.UICollisionBehavior.init()`.
    #[cfg_attr(rydshift, rydshift_tool::apple(init = "init()"))]
    pub fn new(main: MainThread) -> UiCollisionBehavior {
        main.never()
    }
}

/// `UIKit.UICollisionBehavior.Mode`.
#[cfg_attr(
    rydshift,
    rydshift_tool::apple(structure = "UIKit.UICollisionBehavior.Mode")
)]
pub struct UiCollisionBehaviorMode {
    pub(crate) absent: Absent,
}

impl Clone for UiCollisionBehaviorMode {
    #[cfg_attr(rydshift, rydshift_tool::apple(identity))]
    fn clone(&self) -> Self {
        match self.absent {}
    }
}

impl UiCollisionBehaviorMode {
    /// `UIKit.UICollisionBehavior.Mode.items`.
    #[cfg_attr(rydshift, rydshift_tool::apple(static_property = "items", main_actor))]
    pub fn items(main: MainThread) -> UiCollisionBehaviorMode {
        main.never()
    }

    /// `UIKit.UICollisionBehavior.Mode.boundaries`.
    #[cfg_attr(
        rydshift,
        rydshift_tool::apple(static_property = "boundaries", main_actor)
    )]
    pub fn boundaries(main: MainThread) -> UiCollisionBehaviorMode {
        main.never()
    }

    /// `UIKit.UICollisionBehavior.Mode.everything`.
    #[cfg_attr(
        rydshift,
        rydshift_tool::apple(static_property = "everything", main_actor)
    )]
    pub fn everything(main: MainThread) -> UiCollisionBehaviorMode {
        main.never()
    }
}

/// `UIKit.UIColor`.
#[cfg_attr(rydshift, rydshift_tool::apple(class = "UIKit.UIColor"))]
pub struct UiColor {
    pub(crate) absent: Absent,
}

impl Clone for UiColor {
    #[cfg_attr(rydshift, rydshift_tool::apple(identity))]
    fn clone(&self) -> Self {
        match self.absent {}
    }
}

impl UiColor {
    /// The value as a `ObjectiveC.NSObject`, a class it descends from.
    #[cfg_attr(rydshift, rydshift_tool::apple(upcast))]
    pub fn as_ns_object(&self) -> NsObject {
        match self.absent {}
    }

    /// The value, where `object` is a `UIKit.UIColor`.
    #[cfg_attr(rydshift, rydshift_tool::apple(downcast))]
    pub fn downcast(object: &NsObject) -> Option<UiColor> {
        let _ = object;
        None
    }

    /// Whether `other` is the same object.
    #[cfg_attr(rydshift, rydshift_tool::apple(identical))]
    pub fn identical(&self, other: &UiColor) -> bool {
        let _ = other;
        match self.absent {}
    }
}
