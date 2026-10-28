// UIKit, the interface of iOS and Mac Catalyst.
//
// Written by `tooling/apple/` from the symbol graphs of Xcode build 17F42's SDKs:
// `pixi run generate:apple` writes it again; never edit it.

impl UiDynamicAnimator {
    /// `UIKit.UIDynamicAnimator.layoutAttributesForSupplementaryView(ofKind:at:)`.
    #[cfg_attr(
        rydshift,
        rydshift_tool::apple(method = "layoutAttributesForSupplementaryView(ofKind:at:)")
    )]
    pub fn layout_attributes_for_supplementary_view(
        &self,
        kind: &str,
        index_path: &IndexPath,
    ) -> Option<UiCollectionViewLayoutAttributes> {
        let _ = (kind, index_path);
        match self.absent {}
    }

    /// `UIKit.UIDynamicAnimator.layoutAttributesForDecorationView(ofKind:at:)`.
    #[cfg_attr(
        rydshift,
        rydshift_tool::apple(method = "layoutAttributesForDecorationView(ofKind:at:)")
    )]
    pub fn layout_attributes_for_decoration_view(
        &self,
        decoration_view_kind: &str,
        index_path: &IndexPath,
    ) -> Option<UiCollectionViewLayoutAttributes> {
        let _ = (decoration_view_kind, index_path);
        match self.absent {}
    }

    /// `UIKit.UIDynamicAnimator.init()`.
    #[cfg_attr(rydshift, rydshift_tool::apple(init = "init()"))]
    pub fn new(platform: Platform) -> UiDynamicAnimator {
        platform.never()
    }
}

/// `UIKit.UIDynamicBehavior`.
#[cfg_attr(
    rydshift,
    rydshift_tool::apple(class = "UIKit.UIDynamicBehavior", main_actor)
)]
pub struct UiDynamicBehavior {
    pub(crate) absent: Absent,
    /// Keeps the value on the main thread, which made it.
    local: PhantomData<*const ()>,
}

impl Clone for UiDynamicBehavior {
    #[cfg_attr(rydshift, rydshift_tool::apple(identity))]
    fn clone(&self) -> Self {
        let _ = self.local;
        match self.absent {}
    }
}

impl UiDynamicBehavior {
    /// The value as a `ObjectiveC.NSObject`, a class it descends from.
    #[cfg_attr(rydshift, rydshift_tool::apple(upcast))]
    pub fn as_ns_object(&self) -> NsObject {
        match self.absent {}
    }

    /// The value, where `object` is a `UIKit.UIDynamicBehavior`.
    #[cfg_attr(rydshift, rydshift_tool::apple(downcast))]
    pub fn downcast(object: &NsObject) -> Option<UiDynamicBehavior> {
        let _ = object;
        None
    }

    /// Whether `other` is the same object.
    #[cfg_attr(rydshift, rydshift_tool::apple(identical))]
    pub fn identical(&self, other: &UiDynamicBehavior) -> bool {
        let _ = other;
        match self.absent {}
    }
}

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
