// UIKit, the interface of iOS and Mac Catalyst.
//
// Written by `tooling/apple/` from the symbol graphs of Xcode build 17F42's SDKs:
// `pixi run generate:apple` writes it again; never edit it.

/// `UIKit.UIDynamicAnimator`.
#[cfg_attr(rydshift, rydshift_tool::apple(class = "UIKit.UIDynamicAnimator"))]
pub struct UiDynamicAnimator {
    pub(crate) absent: Absent,
}

impl Clone for UiDynamicAnimator {
    #[cfg_attr(rydshift, rydshift_tool::apple(identity))]
    fn clone(&self) -> Self {
        match self.absent {}
    }
}

impl UiDynamicAnimator {
    /// The value as a `ObjectiveC.NSObject`, a class it descends from.
    #[cfg_attr(rydshift, rydshift_tool::apple(upcast))]
    pub fn as_ns_object(&self) -> NsObject {
        match self.absent {}
    }

    /// The value, where `object` is a `UIKit.UIDynamicAnimator`.
    #[cfg_attr(rydshift, rydshift_tool::apple(downcast))]
    pub fn downcast(object: &NsObject) -> Option<UiDynamicAnimator> {
        let _ = object;
        None
    }

    /// Whether `other` is the same object.
    #[cfg_attr(rydshift, rydshift_tool::apple(identical))]
    pub fn identical(&self, other: &UiDynamicAnimator) -> bool {
        let _ = other;
        match self.absent {}
    }
}

impl UiDynamicAnimator {
    /// `UIKit.UIDynamicAnimator.init(referenceView:)`.
    #[cfg_attr(rydshift, rydshift_tool::apple(init = "init(referenceView:)"))]
    pub fn with_reference_view(platform: Platform, view: &UiView) -> UiDynamicAnimator {
        let _ = view;
        platform.never()
    }

    /// `UIKit.UIDynamicAnimator.addBehavior(_:)`.
    #[cfg_attr(rydshift, rydshift_tool::apple(method = "addBehavior(_:)"))]
    pub fn add_behavior(&self, behavior: &UiDynamicBehavior) {
        let _ = behavior;
        match self.absent {}
    }

    /// `UIKit.UIDynamicAnimator.removeBehavior(_:)`.
    #[cfg_attr(rydshift, rydshift_tool::apple(method = "removeBehavior(_:)"))]
    pub fn remove_behavior(&self, behavior: &UiDynamicBehavior) {
        let _ = behavior;
        match self.absent {}
    }

    /// `UIKit.UIDynamicAnimator.removeAllBehaviors()`.
    #[cfg_attr(rydshift, rydshift_tool::apple(method = "removeAllBehaviors()"))]
    pub fn remove_all_behaviors(&self) {
        match self.absent {}
    }

    /// `UIKit.UIDynamicAnimator.referenceView`.
    #[cfg_attr(rydshift, rydshift_tool::apple(property = "referenceView"))]
    pub fn reference_view(&self) -> Option<UiView> {
        match self.absent {}
    }

    /// `UIKit.UIDynamicAnimator.behaviors`.
    #[cfg_attr(rydshift, rydshift_tool::apple(property = "behaviors"))]
    pub fn behaviors(&self) -> Vec<UiDynamicBehavior> {
        match self.absent {}
    }

    /// `UIKit.UIDynamicAnimator.isRunning`.
    #[cfg_attr(rydshift, rydshift_tool::apple(property = "isRunning"))]
    pub fn is_running(&self) -> bool {
        match self.absent {}
    }

    /// `UIKit.UIDynamicAnimator.elapsedTime`.
    #[cfg_attr(rydshift, rydshift_tool::apple(property = "elapsedTime"))]
    pub fn elapsed_time(&self) -> f64 {
        match self.absent {}
    }

    /// `UIKit.UIDynamicAnimator.init(collectionViewLayout:)`.
    #[cfg_attr(rydshift, rydshift_tool::apple(init = "init(collectionViewLayout:)"))]
    pub fn with_collection_view_layout(
        platform: Platform,
        layout: &UiCollectionViewLayout,
    ) -> UiDynamicAnimator {
        let _ = layout;
        platform.never()
    }

    /// `UIKit.UIDynamicAnimator.layoutAttributesForCell(at:)`.
    #[cfg_attr(
        rydshift,
        rydshift_tool::apple(method = "layoutAttributesForCell(at:)")
    )]
    pub fn layout_attributes_for_cell(
        &self,
        index_path: &IndexPath,
    ) -> Option<UiCollectionViewLayoutAttributes> {
        let _ = index_path;
        match self.absent {}
    }
}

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
