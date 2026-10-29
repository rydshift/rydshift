// UIKit, the interface of iOS and Mac Catalyst.
//
// Written by `tooling/apple/` from the symbol graphs of Xcode build 17F42's SDKs:
// `pixi run generate:apple` writes it again; never edit it.

impl UiCollectionViewFlowLayoutSectionInsetReference {
    /// `UIKit.UICollectionViewFlowLayout.SectionInsetReference.fromContentInset`.
    pub const FROM_CONTENT_INSET: UiCollectionViewFlowLayoutSectionInsetReference =
        UiCollectionViewFlowLayoutSectionInsetReference(0);

    /// `UIKit.UICollectionViewFlowLayout.SectionInsetReference.fromSafeArea`.
    pub const FROM_SAFE_AREA: UiCollectionViewFlowLayoutSectionInsetReference =
        UiCollectionViewFlowLayoutSectionInsetReference(1);

    /// `UIKit.UICollectionViewFlowLayout.SectionInsetReference.fromLayoutMargins`.
    pub const FROM_LAYOUT_MARGINS: UiCollectionViewFlowLayoutSectionInsetReference =
        UiCollectionViewFlowLayoutSectionInsetReference(2);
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

/// `UIKit.UICollectionViewLayout`.
#[cfg_attr(
    rydshift,
    rydshift_tool::apple(class = "UIKit.UICollectionViewLayout", main_actor)
)]
pub struct UiCollectionViewLayout {
    pub(crate) absent: Absent,
    /// Keeps the value on the main thread, which made it.
    local: PhantomData<*const ()>,
}

impl Clone for UiCollectionViewLayout {
    #[cfg_attr(rydshift, rydshift_tool::apple(identity))]
    fn clone(&self) -> Self {
        let _ = self.local;
        match self.absent {}
    }
}

impl UiCollectionViewLayout {
    /// The value as a `ObjectiveC.NSObject`, a class it descends from.
    #[cfg_attr(rydshift, rydshift_tool::apple(upcast))]
    pub fn as_ns_object(&self) -> NsObject {
        match self.absent {}
    }

    /// The value, where `object` is a `UIKit.UICollectionViewLayout`.
    #[cfg_attr(rydshift, rydshift_tool::apple(downcast))]
    pub fn downcast(object: &NsObject) -> Option<UiCollectionViewLayout> {
        let _ = object;
        None
    }

    /// Whether `other` is the same object.
    #[cfg_attr(rydshift, rydshift_tool::apple(identical))]
    pub fn identical(&self, other: &UiCollectionViewLayout) -> bool {
        let _ = other;
        match self.absent {}
    }
}

impl UiCollectionViewLayout {
    /// `UIKit.UICollectionViewLayout.init()`.
    #[cfg_attr(rydshift, rydshift_tool::apple(init = "init()"))]
    pub fn new(main: MainThread) -> UiCollectionViewLayout {
        main.never()
    }

    /// `UIKit.UICollectionViewLayout.init(coder:)`.
    #[cfg_attr(rydshift, rydshift_tool::apple(init = "init(coder:)"))]
    pub fn with_coder(main: MainThread, coder: &NsCoder) -> Option<UiCollectionViewLayout> {
        let _ = coder;
        main.never()
    }

    /// `UIKit.UICollectionViewLayout.collectionView`.
    #[cfg_attr(rydshift, rydshift_tool::apple(property = "collectionView"))]
    pub fn collection_view(&self) -> Option<UiCollectionView> {
        match self.absent {}
    }

    /// `UIKit.UICollectionViewLayout.invalidateLayout()`.
    #[cfg_attr(rydshift, rydshift_tool::apple(method = "invalidateLayout()"))]
    pub fn invalidate_layout(&self) {
        match self.absent {}
    }

    /// `UIKit.UICollectionViewLayout.invalidateLayout(with:)`.
    #[cfg_attr(rydshift, rydshift_tool::apple(method = "invalidateLayout(with:)"))]
    pub fn invalidate_layout_with(&self, context: &UiCollectionViewLayoutInvalidationContext) {
        let _ = context;
        match self.absent {}
    }

    /// `UIKit.UICollectionViewLayout.register(_:forDecorationViewOfKind:)`.
    #[cfg_attr(
        rydshift,
        rydshift_tool::apple(method = "register(_:forDecorationViewOfKind:)")
    )]
    pub fn register(&self, nib: Option<&UiNib>, element_kind: &str) {
        let _ = (nib, element_kind);
        match self.absent {}
    }

    /// `UIKit.UICollectionViewLayout.prepare()`.
    #[cfg_attr(rydshift, rydshift_tool::apple(method = "prepare()"))]
    pub fn prepare(&self) {
        match self.absent {}
    }

    /// `UIKit.UICollectionViewLayout.layoutAttributesForElements(in:)`.
    #[cfg_attr(
        rydshift,
        rydshift_tool::apple(method = "layoutAttributesForElements(in:)")
    )]
    pub fn layout_attributes_for_elements(
        &self,
        rect: CgRect,
    ) -> Option<Vec<UiCollectionViewLayoutAttributes>> {
        let _ = rect;
        match self.absent {}
    }

    /// `UIKit.UICollectionViewLayout.layoutAttributesForItem(at:)`.
    #[cfg_attr(
        rydshift,
        rydshift_tool::apple(method = "layoutAttributesForItem(at:)")
    )]
    pub fn layout_attributes_for_item(
        &self,
        index_path: &IndexPath,
    ) -> Option<UiCollectionViewLayoutAttributes> {
        let _ = index_path;
        match self.absent {}
    }

    /// `UIKit.UICollectionViewLayout.layoutAttributesForSupplementaryView(ofKind:at:)`.
    #[cfg_attr(
        rydshift,
        rydshift_tool::apple(method = "layoutAttributesForSupplementaryView(ofKind:at:)")
    )]
    pub fn layout_attributes_for_supplementary_view(
        &self,
        element_kind: &str,
        index_path: &IndexPath,
    ) -> Option<UiCollectionViewLayoutAttributes> {
        let _ = (element_kind, index_path);
        match self.absent {}
    }
}
