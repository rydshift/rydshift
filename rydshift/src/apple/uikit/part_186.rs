// UIKit, the interface of iOS and Mac Catalyst.
//
// Written by `tooling/apple/` from the symbol graphs of Xcode build 17F42's SDKs:
// `pixi run generate:apple` writes it again; never edit it.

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

    /// `UIKit.UIDynamicAnimator.items(in:)`.
    #[cfg_attr(rydshift, rydshift_tool::apple(method = "items(in:)"))]
    pub fn items(&self, rect: CgRect) -> Vec<AnyUiDynamicItem> {
        let _ = rect;
        match self.absent {}
    }

    /// `UIKit.UIDynamicAnimator.updateItem(usingCurrentState:)`.
    #[cfg_attr(
        rydshift,
        rydshift_tool::apple(method = "updateItem(usingCurrentState:)")
    )]
    pub fn update_item(&self, item: &AnyUiDynamicItem) {
        let _ = item;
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
}

impl UiDynamicAnimator {
    /// `UIKit.UIDynamicAnimator.delegate`.
    #[cfg_attr(rydshift, rydshift_tool::apple(property = "delegate"))]
    pub fn delegate(&self) -> Option<AnyUiDynamicAnimatorDelegate> {
        match self.absent {}
    }

    /// Sets `UIKit.UIDynamicAnimator.delegate`.
    #[cfg_attr(rydshift, rydshift_tool::apple(property = "delegate", set))]
    pub fn set_delegate(&self, value: Option<&AnyUiDynamicAnimatorDelegate>) {
        let _ = value;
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

/// `any UIKit.UIDynamicAnimatorDelegate`.
#[cfg_attr(
    rydshift,
    rydshift_tool::apple(protocol = "UIKit.UIDynamicAnimatorDelegate", main_actor)
)]
pub struct AnyUiDynamicAnimatorDelegate {
    pub(crate) absent: Absent,
    /// Keeps the value on the main thread, which made it.
    local: PhantomData<*const ()>,
}

impl Clone for AnyUiDynamicAnimatorDelegate {
    #[cfg_attr(rydshift, rydshift_tool::apple(identity))]
    fn clone(&self) -> Self {
        let _ = self.local;
        match self.absent {}
    }
}

impl AnyUiDynamicAnimatorDelegate {
    /// Whether `other` is the same object.
    #[cfg_attr(rydshift, rydshift_tool::apple(identical))]
    pub fn identical(&self, other: &AnyUiDynamicAnimatorDelegate) -> bool {
        let _ = other;
        match self.absent {}
    }
}

impl AnyUiDynamicAnimatorDelegate {
    /// An object that conforms to `UIKit.UIDynamicAnimatorDelegate` by `value`'s impl of `UiDynamicAnimatorDelegate`, holding `value` until
    /// the platform and Rust let go of it.
    #[cfg_attr(rydshift, rydshift_tool::apple(adapt))]
    pub fn new<T: UiDynamicAnimatorDelegate>(
        main: MainThread,
        value: T,
    ) -> AnyUiDynamicAnimatorDelegate {
        let _ = value;
        main.never()
    }
}

/// `UIKit.UIDynamicAnimatorDelegate`, which a type conforms to through an adapter: `AnyUiDynamicAnimatorDelegate::new`.
#[cfg_attr(
    rydshift,
    rydshift_tool::apple(adapter = "UIKit.UIDynamicAnimatorDelegate")
)]
pub trait UiDynamicAnimatorDelegate: Sized + 'static {
    /// `UIKit.UIDynamicAnimatorDelegate.dynamicAnimatorDidPause(_:)`.
    #[cfg_attr(
        rydshift,
        rydshift_tool::apple(requirement = "dynamicAnimatorDidPause(_:)")
    )]
    fn dynamic_animator_did_pause(&self, main: MainThread, animator: UiDynamicAnimator) {
        let _ = animator;
        main.never()
    }

    /// `UIKit.UIDynamicAnimatorDelegate.dynamicAnimatorWillResume(_:)`.
    #[cfg_attr(
        rydshift,
        rydshift_tool::apple(requirement = "dynamicAnimatorWillResume(_:)")
    )]
    fn dynamic_animator_will_resume(&self, main: MainThread, animator: UiDynamicAnimator) {
        let _ = animator;
        main.never()
    }
}
