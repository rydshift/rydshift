// UIKit, the interface of iOS and Mac Catalyst.
//
// Written by `tooling/apple/` from the symbol graphs of Xcode build 17F42's SDKs:
// `pixi run generate:apple` writes it again; never edit it.

/// `UIKit.UICollectionViewUpdateItem`.
#[cfg_attr(
    rydshift,
    rydshift_tool::apple(class = "UIKit.UICollectionViewUpdateItem", main_actor)
)]
pub struct UiCollectionViewUpdateItem {
    pub(crate) absent: Absent,
    /// Keeps the value on the main thread, which made it.
    local: PhantomData<*const ()>,
}

impl Clone for UiCollectionViewUpdateItem {
    #[cfg_attr(rydshift, rydshift_tool::apple(identity))]
    fn clone(&self) -> Self {
        let _ = self.local;
        match self.absent {}
    }
}

impl UiCollectionViewUpdateItem {
    /// The value as a `ObjectiveC.NSObject`, a class it descends from.
    #[cfg_attr(rydshift, rydshift_tool::apple(upcast))]
    pub fn as_ns_object(&self) -> NsObject {
        match self.absent {}
    }

    /// The value, where `object` is a `UIKit.UICollectionViewUpdateItem`.
    #[cfg_attr(rydshift, rydshift_tool::apple(downcast))]
    pub fn downcast(object: &NsObject) -> Option<UiCollectionViewUpdateItem> {
        let _ = object;
        None
    }

    /// Whether `other` is the same object.
    #[cfg_attr(rydshift, rydshift_tool::apple(identical))]
    pub fn identical(&self, other: &UiCollectionViewUpdateItem) -> bool {
        let _ = other;
        match self.absent {}
    }
}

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
    rydshift_tool::apple(raw = "UIKit.UICollectionViewUpdateItem.Action")
)]
#[derive(Clone, Copy, PartialEq, Eq, Hash, Debug)]
pub struct UiCollectionViewUpdateItemAction(pub isize);

impl UiCollectionViewUpdateItemAction {
    /// `UIKit.UICollectionViewUpdateItem.Action.insert`.
    pub const INSERT: UiCollectionViewUpdateItemAction = UiCollectionViewUpdateItemAction(0);

    /// `UIKit.UICollectionViewUpdateItem.Action.delete`.
    pub const DELETE: UiCollectionViewUpdateItemAction = UiCollectionViewUpdateItemAction(1);

    /// `UIKit.UICollectionViewUpdateItem.Action.reload`.
    pub const RELOAD: UiCollectionViewUpdateItemAction = UiCollectionViewUpdateItemAction(2);

    /// `UIKit.UICollectionViewUpdateItem.Action.move`.
    pub const MOVE: UiCollectionViewUpdateItemAction = UiCollectionViewUpdateItemAction(3);

    /// `UIKit.UICollectionViewUpdateItem.Action.none`.
    pub const NONE: UiCollectionViewUpdateItemAction = UiCollectionViewUpdateItemAction(4);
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
    /// `UIKit.UICollisionBehavior.init(items:)`.
    #[cfg_attr(rydshift, rydshift_tool::apple(init = "init(items:)"))]
    pub fn with_items(main: MainThread, items: &[&AnyUiDynamicItem]) -> UiCollisionBehavior {
        let _ = items;
        main.never()
    }

    /// `UIKit.UICollisionBehavior.addItem(_:)`.
    #[cfg_attr(rydshift, rydshift_tool::apple(method = "addItem(_:)"))]
    pub fn add_item(&self, item: &AnyUiDynamicItem) {
        let _ = item;
        match self.absent {}
    }

    /// `UIKit.UICollisionBehavior.removeItem(_:)`.
    #[cfg_attr(rydshift, rydshift_tool::apple(method = "removeItem(_:)"))]
    pub fn remove_item(&self, item: &AnyUiDynamicItem) {
        let _ = item;
        match self.absent {}
    }

    /// `UIKit.UICollisionBehavior.items`.
    #[cfg_attr(rydshift, rydshift_tool::apple(property = "items"))]
    pub fn items(&self) -> Vec<AnyUiDynamicItem> {
        match self.absent {}
    }

    /// `UIKit.UICollisionBehavior.collisionMode`.
    #[cfg_attr(rydshift, rydshift_tool::apple(property = "collisionMode"))]
    pub fn collision_mode(&self) -> UiCollisionBehaviorMode {
        match self.absent {}
    }

    /// Sets `UIKit.UICollisionBehavior.collisionMode`.
    #[cfg_attr(rydshift, rydshift_tool::apple(property = "collisionMode", set))]
    pub fn set_collision_mode(&self, value: UiCollisionBehaviorMode) {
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
    pub fn set_translates_reference_bounds_into_boundary_with(&self, insets: UiEdgeInsets) {
        let _ = insets;
        match self.absent {}
    }

    /// `UIKit.UICollisionBehavior.addBoundary(withIdentifier:for:)`.
    #[cfg_attr(
        rydshift,
        rydshift_tool::apple(method = "addBoundary(withIdentifier:for:)")
    )]
    pub fn add_boundary_with_identifier_for(
        &self,
        identifier: &AnyNsCopying,
        bezier_path: &UiBezierPath,
    ) {
        let _ = (identifier, bezier_path);
        match self.absent {}
    }
}
