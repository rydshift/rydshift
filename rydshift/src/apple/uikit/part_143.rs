// UIKit, the interface of iOS and Mac Catalyst.
//
// Written by `tooling/apple/` from the symbol graphs of Xcode build 17F42's SDKs:
// `pixi run generate:apple` writes it again; never edit it.

impl UiCollisionBehavior {
    /// `UIKit.UICollisionBehavior.addBoundary(withIdentifier:from:to:)`.
    #[cfg_attr(
        rydshift,
        rydshift_tool::apple(method = "addBoundary(withIdentifier:from:to:)")
    )]
    pub fn add_boundary_with_identifier_from_to(
        &self,
        identifier: &AnyNsCopying,
        p_1: CgPoint,
        p_2: CgPoint,
    ) {
        let _ = (identifier, p_1, p_2);
        match self.absent {}
    }

    /// `UIKit.UICollisionBehavior.boundary(withIdentifier:)`.
    #[cfg_attr(rydshift, rydshift_tool::apple(method = "boundary(withIdentifier:)"))]
    pub fn boundary(&self, identifier: &AnyNsCopying) -> Option<UiBezierPath> {
        let _ = identifier;
        match self.absent {}
    }

    /// `UIKit.UICollisionBehavior.removeBoundary(withIdentifier:)`.
    #[cfg_attr(
        rydshift,
        rydshift_tool::apple(method = "removeBoundary(withIdentifier:)")
    )]
    pub fn remove_boundary(&self, identifier: &AnyNsCopying) {
        let _ = identifier;
        match self.absent {}
    }

    /// `UIKit.UICollisionBehavior.boundaryIdentifiers`.
    #[cfg_attr(rydshift, rydshift_tool::apple(property = "boundaryIdentifiers"))]
    pub fn boundary_identifiers(&self) -> Option<Vec<AnyNsCopying>> {
        match self.absent {}
    }

    /// `UIKit.UICollisionBehavior.removeAllBoundaries()`.
    #[cfg_attr(rydshift, rydshift_tool::apple(method = "removeAllBoundaries()"))]
    pub fn remove_all_boundaries(&self) {
        match self.absent {}
    }

    /// `UIKit.UICollisionBehavior.collisionDelegate`.
    #[cfg_attr(rydshift, rydshift_tool::apple(property = "collisionDelegate"))]
    pub fn collision_delegate(&self) -> Option<AnyUiCollisionBehaviorDelegate> {
        match self.absent {}
    }

    /// Sets `UIKit.UICollisionBehavior.collisionDelegate`.
    #[cfg_attr(rydshift, rydshift_tool::apple(property = "collisionDelegate", set))]
    pub fn set_collision_delegate(&self, value: Option<&AnyUiCollisionBehaviorDelegate>) {
        let _ = value;
        match self.absent {}
    }

    /// `UIKit.UICollisionBehavior.init()`.
    #[cfg_attr(rydshift, rydshift_tool::apple(init = "init()"))]
    pub fn new(main: MainThread) -> UiCollisionBehavior {
        main.never()
    }
}

/// `any UIKit.UICollisionBehaviorDelegate`.
#[cfg_attr(
    rydshift,
    rydshift_tool::apple(protocol = "UIKit.UICollisionBehaviorDelegate", main_actor)
)]
pub struct AnyUiCollisionBehaviorDelegate {
    pub(crate) absent: Absent,
    /// Keeps the value on the main thread, which made it.
    local: PhantomData<*const ()>,
}

impl Clone for AnyUiCollisionBehaviorDelegate {
    #[cfg_attr(rydshift, rydshift_tool::apple(identity))]
    fn clone(&self) -> Self {
        let _ = self.local;
        match self.absent {}
    }
}

impl AnyUiCollisionBehaviorDelegate {
    /// Whether `other` is the same object.
    #[cfg_attr(rydshift, rydshift_tool::apple(identical))]
    pub fn identical(&self, other: &AnyUiCollisionBehaviorDelegate) -> bool {
        let _ = other;
        match self.absent {}
    }
}

impl AnyUiCollisionBehaviorDelegate {
    /// An object that conforms to `UIKit.UICollisionBehaviorDelegate` by `value`'s impl of `UiCollisionBehaviorDelegate`, holding `value` until
    /// the platform and Rust let go of it.
    #[cfg_attr(rydshift, rydshift_tool::apple(adapt))]
    pub fn new<T: UiCollisionBehaviorDelegate>(
        main: MainThread,
        value: T,
    ) -> AnyUiCollisionBehaviorDelegate {
        let _ = value;
        main.never()
    }
}

/// `UIKit.UICollisionBehaviorDelegate`, which a type conforms to through an adapter: `AnyUiCollisionBehaviorDelegate::new`.
#[cfg_attr(
    rydshift,
    rydshift_tool::apple(adapter = "UIKit.UICollisionBehaviorDelegate")
)]
pub trait UiCollisionBehaviorDelegate: Sized + 'static {
    /// `UIKit.UICollisionBehaviorDelegate.collisionBehavior(_:beganContactFor:with:at:)`.
    #[cfg_attr(
        rydshift,
        rydshift_tool::apple(requirement = "collisionBehavior(_:beganContactFor:with:at:)")
    )]
    fn collision_behavior_began_contact_for_with_at(
        &self,
        main: MainThread,
        behavior: UiCollisionBehavior,
        item_1: AnyUiDynamicItem,
        item_2: AnyUiDynamicItem,
        p: CgPoint,
    ) {
        let _ = (behavior, item_1, item_2, p);
        main.never()
    }

    /// `UIKit.UICollisionBehaviorDelegate.collisionBehavior(_:beganContactFor:withBoundaryIdentifier:at:)`.
    #[cfg_attr(
        rydshift,
        rydshift_tool::apple(
            requirement = "collisionBehavior(_:beganContactFor:withBoundaryIdentifier:at:)"
        )
    )]
    fn collision_behavior_began_contact_for_with_boundary_identifier_at(
        &self,
        main: MainThread,
        behavior: UiCollisionBehavior,
        item: AnyUiDynamicItem,
        identifier: Option<AnyNsCopying>,
        p: CgPoint,
    ) {
        let _ = (behavior, item, identifier, p);
        main.never()
    }

    /// `UIKit.UICollisionBehaviorDelegate.collisionBehavior(_:endedContactFor:with:)`.
    #[cfg_attr(
        rydshift,
        rydshift_tool::apple(requirement = "collisionBehavior(_:endedContactFor:with:)")
    )]
    fn collision_behavior_ended_contact_for_with(
        &self,
        main: MainThread,
        behavior: UiCollisionBehavior,
        item_1: AnyUiDynamicItem,
        item_2: AnyUiDynamicItem,
    ) {
        let _ = (behavior, item_1, item_2);
        main.never()
    }

    /// `UIKit.UICollisionBehaviorDelegate.collisionBehavior(_:endedContactFor:withBoundaryIdentifier:)`.
    #[cfg_attr(
        rydshift,
        rydshift_tool::apple(
            requirement = "collisionBehavior(_:endedContactFor:withBoundaryIdentifier:)"
        )
    )]
    fn collision_behavior_ended_contact_for_with_boundary_identifier(
        &self,
        main: MainThread,
        behavior: UiCollisionBehavior,
        item: AnyUiDynamicItem,
        identifier: Option<AnyNsCopying>,
    ) {
        let _ = (behavior, item, identifier);
        main.never()
    }
}

/// `UIKit.UICollisionBehavior.Mode`.
#[cfg_attr(
    rydshift,
    rydshift_tool::apple(raw = "UIKit.UICollisionBehavior.Mode", options)
)]
#[derive(Clone, Copy, PartialEq, Eq, Hash, Debug)]
pub struct UiCollisionBehaviorMode(pub usize);

impl std::ops::BitOr for UiCollisionBehaviorMode {
    type Output = UiCollisionBehaviorMode;

    fn bitor(self, other: UiCollisionBehaviorMode) -> UiCollisionBehaviorMode {
        UiCollisionBehaviorMode(self.0 | other.0)
    }
}

impl UiCollisionBehaviorMode {
    /// `UIKit.UICollisionBehavior.Mode.items`.
    pub const ITEMS: UiCollisionBehaviorMode = UiCollisionBehaviorMode(1);

    /// `UIKit.UICollisionBehavior.Mode.boundaries`.
    pub const BOUNDARIES: UiCollisionBehaviorMode = UiCollisionBehaviorMode(2);

    /// `UIKit.UICollisionBehavior.Mode.everything`.
    pub const EVERYTHING: UiCollisionBehaviorMode = UiCollisionBehaviorMode(18446744073709551615);
}
