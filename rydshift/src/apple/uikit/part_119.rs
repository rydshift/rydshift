// UIKit, the interface of iOS and Mac Catalyst.
//
// Written by `tooling/apple/` from the symbol graphs of Xcode build 17F42's SDKs:
// `pixi run generate:apple` writes it again; never edit it.

impl UiCollectionViewCompositionalLayoutConfiguration {
    /// `UIKit.UICollectionViewCompositionalLayoutConfiguration.scrollDirection`.
    #[cfg_attr(rydshift, rydshift_tool::apple(property = "scrollDirection"))]
    pub fn scroll_direction(&self) -> UiCollectionViewScrollDirection {
        match self.absent {}
    }

    /// Sets `UIKit.UICollectionViewCompositionalLayoutConfiguration.scrollDirection`.
    #[cfg_attr(rydshift, rydshift_tool::apple(property = "scrollDirection", set))]
    pub fn set_scroll_direction(&self, value: UiCollectionViewScrollDirection) {
        let _ = value;
        match self.absent {}
    }

    /// `UIKit.UICollectionViewCompositionalLayoutConfiguration.interSectionSpacing`.
    #[cfg_attr(rydshift, rydshift_tool::apple(property = "interSectionSpacing"))]
    pub fn inter_section_spacing(&self) -> f64 {
        match self.absent {}
    }

    /// Sets `UIKit.UICollectionViewCompositionalLayoutConfiguration.interSectionSpacing`.
    #[cfg_attr(rydshift, rydshift_tool::apple(property = "interSectionSpacing", set))]
    pub fn set_inter_section_spacing(&self, value: f64) {
        let _ = value;
        match self.absent {}
    }

    /// `UIKit.UICollectionViewCompositionalLayoutConfiguration.boundarySupplementaryItems`.
    #[cfg_attr(
        rydshift,
        rydshift_tool::apple(property = "boundarySupplementaryItems")
    )]
    pub fn boundary_supplementary_items(&self) -> Vec<NsCollectionLayoutBoundarySupplementaryItem> {
        match self.absent {}
    }

    /// Sets `UIKit.UICollectionViewCompositionalLayoutConfiguration.boundarySupplementaryItems`.
    #[cfg_attr(
        rydshift,
        rydshift_tool::apple(property = "boundarySupplementaryItems", set)
    )]
    pub fn set_boundary_supplementary_items(
        &self,
        value: &[&NsCollectionLayoutBoundarySupplementaryItem],
    ) {
        let _ = value;
        match self.absent {}
    }

    /// `UIKit.UICollectionViewCompositionalLayoutConfiguration.contentInsetsReference`.
    #[cfg_attr(rydshift, rydshift_tool::apple(property = "contentInsetsReference"))]
    pub fn content_insets_reference(&self) -> UiContentInsetsReference {
        match self.absent {}
    }

    /// Sets `UIKit.UICollectionViewCompositionalLayoutConfiguration.contentInsetsReference`.
    #[cfg_attr(
        rydshift,
        rydshift_tool::apple(property = "contentInsetsReference", set)
    )]
    pub fn set_content_insets_reference(&self, value: UiContentInsetsReference) {
        let _ = value;
        match self.absent {}
    }

    /// `UIKit.UICollectionViewCompositionalLayoutConfiguration.init()`.
    #[cfg_attr(rydshift, rydshift_tool::apple(init = "init()"))]
    pub fn new(main: MainThread) -> UiCollectionViewCompositionalLayoutConfiguration {
        main.never()
    }
}

/// `UIKit.UICollectionViewController`.
#[cfg_attr(
    rydshift,
    rydshift_tool::apple(class = "UIKit.UICollectionViewController", main_actor)
)]
pub struct UiCollectionViewController {
    pub(crate) absent: Absent,
    /// Keeps the value on the main thread, which made it.
    local: PhantomData<*const ()>,
}

impl Clone for UiCollectionViewController {
    #[cfg_attr(rydshift, rydshift_tool::apple(identity))]
    fn clone(&self) -> Self {
        let _ = self.local;
        match self.absent {}
    }
}

impl UiCollectionViewController {
    /// The value as a `UIKit.UIViewController`, a class it descends from.
    #[cfg_attr(rydshift, rydshift_tool::apple(upcast))]
    pub fn as_ui_view_controller(&self) -> UiViewController {
        match self.absent {}
    }

    /// The value as a `UIKit.UIResponder`, a class it descends from.
    #[cfg_attr(rydshift, rydshift_tool::apple(upcast))]
    pub fn as_ui_responder(&self) -> UiResponder {
        match self.absent {}
    }

    /// The value as a `ObjectiveC.NSObject`, a class it descends from.
    #[cfg_attr(rydshift, rydshift_tool::apple(upcast))]
    pub fn as_ns_object(&self) -> NsObject {
        match self.absent {}
    }

    /// The value, where `object` is a `UIKit.UICollectionViewController`.
    #[cfg_attr(rydshift, rydshift_tool::apple(downcast))]
    pub fn downcast(object: &NsObject) -> Option<UiCollectionViewController> {
        let _ = object;
        None
    }

    /// Whether `other` is the same object.
    #[cfg_attr(rydshift, rydshift_tool::apple(identical))]
    pub fn identical(&self, other: &UiCollectionViewController) -> bool {
        let _ = other;
        match self.absent {}
    }
}

impl UiCollectionViewController {
    /// `UIKit.UICollectionViewController.init(collectionViewLayout:)`.
    #[cfg_attr(rydshift, rydshift_tool::apple(init = "init(collectionViewLayout:)"))]
    pub fn with_collection_view_layout(
        main: MainThread,
        layout: &UiCollectionViewLayout,
    ) -> UiCollectionViewController {
        let _ = layout;
        main.never()
    }

    /// `UIKit.UICollectionViewController.init(nibName:bundle:)`.
    #[cfg_attr(rydshift, rydshift_tool::apple(init = "init(nibName:bundle:)"))]
    pub fn with_nib_name_bundle(
        main: MainThread,
        nib_name_or_nil: Option<&str>,
        nib_bundle_or_nil: Option<&Bundle>,
    ) -> UiCollectionViewController {
        let _ = (nib_name_or_nil, nib_bundle_or_nil);
        main.never()
    }

    /// `UIKit.UICollectionViewController.init(coder:)`.
    #[cfg_attr(rydshift, rydshift_tool::apple(init = "init(coder:)"))]
    pub fn with_coder(main: MainThread, coder: &NsCoder) -> Option<UiCollectionViewController> {
        let _ = coder;
        main.never()
    }

    /// `UIKit.UICollectionViewController.collectionView`.
    #[cfg_attr(rydshift, rydshift_tool::apple(property = "collectionView"))]
    pub fn collection_view(&self) -> Option<UiCollectionView> {
        match self.absent {}
    }

    /// Sets `UIKit.UICollectionViewController.collectionView`.
    #[cfg_attr(rydshift, rydshift_tool::apple(property = "collectionView", set))]
    pub fn set_collection_view(&self, value: Option<&UiCollectionView>) {
        let _ = value;
        match self.absent {}
    }

    /// `UIKit.UICollectionViewController.clearsSelectionOnViewWillAppear`.
    #[cfg_attr(
        rydshift,
        rydshift_tool::apple(property = "clearsSelectionOnViewWillAppear")
    )]
    pub fn clears_selection_on_view_will_appear(&self) -> bool {
        match self.absent {}
    }

    /// Sets `UIKit.UICollectionViewController.clearsSelectionOnViewWillAppear`.
    #[cfg_attr(
        rydshift,
        rydshift_tool::apple(property = "clearsSelectionOnViewWillAppear", set)
    )]
    pub fn set_clears_selection_on_view_will_appear(&self, value: bool) {
        let _ = value;
        match self.absent {}
    }

    /// `UIKit.UICollectionViewController.useLayoutToLayoutNavigationTransitions`.
    #[cfg_attr(
        rydshift,
        rydshift_tool::apple(property = "useLayoutToLayoutNavigationTransitions")
    )]
    pub fn use_layout_to_layout_navigation_transitions(&self) -> bool {
        match self.absent {}
    }

    /// Sets `UIKit.UICollectionViewController.useLayoutToLayoutNavigationTransitions`.
    #[cfg_attr(
        rydshift,
        rydshift_tool::apple(property = "useLayoutToLayoutNavigationTransitions", set)
    )]
    pub fn set_use_layout_to_layout_navigation_transitions(&self, value: bool) {
        let _ = value;
        match self.absent {}
    }

    /// `UIKit.UICollectionViewController.collectionViewLayout`.
    #[cfg_attr(rydshift, rydshift_tool::apple(property = "collectionViewLayout"))]
    pub fn collection_view_layout(&self) -> UiCollectionViewLayout {
        match self.absent {}
    }
}
