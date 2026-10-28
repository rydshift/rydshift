// UIKit, the interface of iOS and Mac Catalyst.
//
// Written by `tooling/apple/` from the symbol graphs of Xcode build 17F42's SDKs:
// `pixi run generate:apple` writes it again; never edit it.

impl UiCollectionViewFlowLayout {
    /// `UIKit.UICollectionViewFlowLayout.sectionFootersPinToVisibleBounds`.
    #[cfg_attr(
        rydshift,
        rydshift_tool::apple(property = "sectionFootersPinToVisibleBounds")
    )]
    pub fn section_footers_pin_to_visible_bounds(&self) -> bool {
        match self.absent {}
    }

    /// Sets `UIKit.UICollectionViewFlowLayout.sectionFootersPinToVisibleBounds`.
    #[cfg_attr(
        rydshift,
        rydshift_tool::apple(property = "sectionFootersPinToVisibleBounds", set)
    )]
    pub fn set_section_footers_pin_to_visible_bounds(&self, value: bool) {
        let _ = value;
        match self.absent {}
    }

    /// `UIKit.UICollectionViewFlowLayout.automaticSize`.
    #[cfg_attr(rydshift, rydshift_tool::apple(static_property = "automaticSize"))]
    pub fn automatic_size(main: MainThread) -> CgSize {
        main.never()
    }

    /// `UIKit.UICollectionViewFlowLayout.init()`.
    #[cfg_attr(rydshift, rydshift_tool::apple(init = "init()"))]
    pub fn new(main: MainThread) -> UiCollectionViewFlowLayout {
        main.never()
    }

    /// `UIKit.UICollectionViewFlowLayout.init(coder:)`.
    #[cfg_attr(rydshift, rydshift_tool::apple(init = "init(coder:)"))]
    pub fn with_coder(main: MainThread, coder: &NsCoder) -> Option<UiCollectionViewFlowLayout> {
        let _ = coder;
        main.never()
    }
}

/// `UIKit.UICollectionViewFlowLayoutInvalidationContext`.
#[cfg_attr(
    rydshift,
    rydshift_tool::apple(
        class = "UIKit.UICollectionViewFlowLayoutInvalidationContext",
        main_actor
    )
)]
pub struct UiCollectionViewFlowLayoutInvalidationContext {
    pub(crate) absent: Absent,
    /// Keeps the value on the main thread, which made it.
    local: PhantomData<*const ()>,
}

impl Clone for UiCollectionViewFlowLayoutInvalidationContext {
    #[cfg_attr(rydshift, rydshift_tool::apple(identity))]
    fn clone(&self) -> Self {
        let _ = self.local;
        match self.absent {}
    }
}

impl UiCollectionViewFlowLayoutInvalidationContext {
    /// The value as a `UIKit.UICollectionViewLayoutInvalidationContext`, a class it descends from.
    #[cfg_attr(rydshift, rydshift_tool::apple(upcast))]
    pub fn as_ui_collection_view_layout_invalidation_context(
        &self,
    ) -> UiCollectionViewLayoutInvalidationContext {
        match self.absent {}
    }

    /// The value as a `ObjectiveC.NSObject`, a class it descends from.
    #[cfg_attr(rydshift, rydshift_tool::apple(upcast))]
    pub fn as_ns_object(&self) -> NsObject {
        match self.absent {}
    }

    /// The value, where `object` is a `UIKit.UICollectionViewFlowLayoutInvalidationContext`.
    #[cfg_attr(rydshift, rydshift_tool::apple(downcast))]
    pub fn downcast(object: &NsObject) -> Option<UiCollectionViewFlowLayoutInvalidationContext> {
        let _ = object;
        None
    }

    /// Whether `other` is the same object.
    #[cfg_attr(rydshift, rydshift_tool::apple(identical))]
    pub fn identical(&self, other: &UiCollectionViewFlowLayoutInvalidationContext) -> bool {
        let _ = other;
        match self.absent {}
    }
}

impl UiCollectionViewFlowLayoutInvalidationContext {
    /// `UIKit.UICollectionViewFlowLayoutInvalidationContext.invalidateFlowLayoutDelegateMetrics`.
    #[cfg_attr(
        rydshift,
        rydshift_tool::apple(property = "invalidateFlowLayoutDelegateMetrics")
    )]
    pub fn invalidate_flow_layout_delegate_metrics(&self) -> bool {
        match self.absent {}
    }

    /// Sets `UIKit.UICollectionViewFlowLayoutInvalidationContext.invalidateFlowLayoutDelegateMetrics`.
    #[cfg_attr(
        rydshift,
        rydshift_tool::apple(property = "invalidateFlowLayoutDelegateMetrics", set)
    )]
    pub fn set_invalidate_flow_layout_delegate_metrics(&self, value: bool) {
        let _ = value;
        match self.absent {}
    }

    /// `UIKit.UICollectionViewFlowLayoutInvalidationContext.invalidateFlowLayoutAttributes`.
    #[cfg_attr(
        rydshift,
        rydshift_tool::apple(property = "invalidateFlowLayoutAttributes")
    )]
    pub fn invalidate_flow_layout_attributes(&self) -> bool {
        match self.absent {}
    }

    /// Sets `UIKit.UICollectionViewFlowLayoutInvalidationContext.invalidateFlowLayoutAttributes`.
    #[cfg_attr(
        rydshift,
        rydshift_tool::apple(property = "invalidateFlowLayoutAttributes", set)
    )]
    pub fn set_invalidate_flow_layout_attributes(&self, value: bool) {
        let _ = value;
        match self.absent {}
    }

    /// `UIKit.UICollectionViewFlowLayoutInvalidationContext.init()`.
    #[cfg_attr(rydshift, rydshift_tool::apple(init = "init()"))]
    pub fn new(main: MainThread) -> UiCollectionViewFlowLayoutInvalidationContext {
        main.never()
    }
}

/// `UIKit.UICollectionViewFlowLayout.SectionInsetReference`.
#[cfg_attr(
    rydshift,
    rydshift_tool::apple(cases = "UIKit.UICollectionViewFlowLayout.SectionInsetReference")
)]
#[derive(Clone, Copy, PartialEq, Eq, Hash, Debug)]
pub enum UiCollectionViewFlowLayoutSectionInsetReference {
    #[cfg_attr(rydshift, rydshift_tool::apple(case = "fromContentInset"))]
    FromContentInset,
    #[cfg_attr(rydshift, rydshift_tool::apple(case = "fromSafeArea"))]
    FromSafeArea,
    #[cfg_attr(rydshift, rydshift_tool::apple(case = "fromLayoutMargins"))]
    FromLayoutMargins,
}

/// `UIKit.UICollectionViewFocusUpdateContext`.
#[cfg_attr(
    rydshift,
    rydshift_tool::apple(class = "UIKit.UICollectionViewFocusUpdateContext", main_actor)
)]
pub struct UiCollectionViewFocusUpdateContext {
    pub(crate) absent: Absent,
    /// Keeps the value on the main thread, which made it.
    local: PhantomData<*const ()>,
}

impl Clone for UiCollectionViewFocusUpdateContext {
    #[cfg_attr(rydshift, rydshift_tool::apple(identity))]
    fn clone(&self) -> Self {
        let _ = self.local;
        match self.absent {}
    }
}

impl UiCollectionViewFocusUpdateContext {
    /// The value as a `UIKit.UIFocusUpdateContext`, a class it descends from.
    #[cfg_attr(rydshift, rydshift_tool::apple(upcast))]
    pub fn as_ui_focus_update_context(&self) -> UiFocusUpdateContext {
        match self.absent {}
    }

    /// The value as a `ObjectiveC.NSObject`, a class it descends from.
    #[cfg_attr(rydshift, rydshift_tool::apple(upcast))]
    pub fn as_ns_object(&self) -> NsObject {
        match self.absent {}
    }

    /// The value, where `object` is a `UIKit.UICollectionViewFocusUpdateContext`.
    #[cfg_attr(rydshift, rydshift_tool::apple(downcast))]
    pub fn downcast(object: &NsObject) -> Option<UiCollectionViewFocusUpdateContext> {
        let _ = object;
        None
    }

    /// Whether `other` is the same object.
    #[cfg_attr(rydshift, rydshift_tool::apple(identical))]
    pub fn identical(&self, other: &UiCollectionViewFocusUpdateContext) -> bool {
        let _ = other;
        match self.absent {}
    }
}

impl UiCollectionViewFocusUpdateContext {
    /// `UIKit.UICollectionViewFocusUpdateContext.previouslyFocusedIndexPath`.
    #[cfg_attr(
        rydshift,
        rydshift_tool::apple(property = "previouslyFocusedIndexPath")
    )]
    pub fn previously_focused_index_path(&self) -> Option<IndexPath> {
        match self.absent {}
    }

    /// `UIKit.UICollectionViewFocusUpdateContext.nextFocusedIndexPath`.
    #[cfg_attr(rydshift, rydshift_tool::apple(property = "nextFocusedIndexPath"))]
    pub fn next_focused_index_path(&self) -> Option<IndexPath> {
        match self.absent {}
    }

    /// `UIKit.UICollectionViewFocusUpdateContext.init()`.
    #[cfg_attr(rydshift, rydshift_tool::apple(init = "init()"))]
    pub fn new(main: MainThread) -> UiCollectionViewFocusUpdateContext {
        main.never()
    }
}
