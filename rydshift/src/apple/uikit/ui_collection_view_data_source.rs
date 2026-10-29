// UIKit, the interface of iOS and Mac Catalyst.
//
// Written by `tooling/apple/` from the symbol graphs of Xcode build 17F42's SDKs:
// `pixi run generate:apple` writes it again; never edit it.

/// `UIKit.UICollectionViewDataSource`, which a type conforms to through an adapter: `AnyUiCollectionViewDataSource::new`.
#[cfg_attr(
    rydshift,
    rydshift_tool::apple(adapter = "UIKit.UICollectionViewDataSource")
)]
pub trait UiCollectionViewDataSource: Sized + 'static {
    /// `UIKit.UICollectionViewDataSource.collectionView(_:canMoveItemAt:)`.
    #[cfg_attr(
        rydshift,
        rydshift_tool::apple(requirement = "collectionView(_:canMoveItemAt:)")
    )]
    fn collection_view_can_move_item_at(
        &self,
        main: MainThread,
        collection_view: UiCollectionView,
        index_path: IndexPath,
    ) -> bool {
        let _ = (collection_view, index_path);
        main.never()
    }

    /// `UIKit.UICollectionViewDataSource.collectionView(_:cellForItemAt:)`.
    #[cfg_attr(
        rydshift,
        rydshift_tool::apple(requirement = "collectionView(_:cellForItemAt:)")
    )]
    fn collection_view_cell_for_item_at(
        &self,
        main: MainThread,
        collection_view: UiCollectionView,
        index_path: IndexPath,
    ) -> UiCollectionViewCell;

    /// `UIKit.UICollectionViewDataSource.collectionView(_:indexPathForIndexTitle:at:)`.
    #[cfg_attr(
        rydshift,
        rydshift_tool::apple(requirement = "collectionView(_:indexPathForIndexTitle:at:)")
    )]
    fn collection_view_index_path_for_index_title_at(
        &self,
        main: MainThread,
        collection_view: UiCollectionView,
        title: String,
        index: isize,
    ) -> IndexPath {
        let _ = (collection_view, title, index);
        main.never()
    }

    /// `UIKit.UICollectionViewDataSource.collectionView(_:moveItemAt:to:)`.
    #[cfg_attr(
        rydshift,
        rydshift_tool::apple(requirement = "collectionView(_:moveItemAt:to:)")
    )]
    fn collection_view_move_item_at_to(
        &self,
        main: MainThread,
        collection_view: UiCollectionView,
        source_index_path: IndexPath,
        destination_index_path: IndexPath,
    ) {
        let _ = (collection_view, source_index_path, destination_index_path);
        main.never()
    }

    /// `UIKit.UICollectionViewDataSource.collectionView(_:numberOfItemsInSection:)`.
    #[cfg_attr(
        rydshift,
        rydshift_tool::apple(requirement = "collectionView(_:numberOfItemsInSection:)")
    )]
    fn collection_view_number_of_items_in_section(
        &self,
        main: MainThread,
        collection_view: UiCollectionView,
        section: isize,
    ) -> isize;

    /// `UIKit.UICollectionViewDataSource.collectionView(_:viewForSupplementaryElementOfKind:at:)`.
    #[cfg_attr(
        rydshift,
        rydshift_tool::apple(
            requirement = "collectionView(_:viewForSupplementaryElementOfKind:at:)"
        )
    )]
    fn collection_view_view_for_supplementary_element_of_kind_at(
        &self,
        main: MainThread,
        collection_view: UiCollectionView,
        kind: String,
        index_path: IndexPath,
    ) -> UiCollectionReusableView {
        let _ = (collection_view, kind, index_path);
        main.never()
    }

    /// `UIKit.UICollectionViewDataSource.indexTitles(for:)`.
    #[cfg_attr(rydshift, rydshift_tool::apple(requirement = "indexTitles(for:)"))]
    fn index_titles(
        &self,
        main: MainThread,
        collection_view: UiCollectionView,
    ) -> Option<Vec<String>> {
        let _ = collection_view;
        main.never()
    }

    /// `UIKit.UICollectionViewDataSource.numberOfSections(in:)`.
    #[cfg_attr(rydshift, rydshift_tool::apple(requirement = "numberOfSections(in:)"))]
    fn number_of_sections(&self, main: MainThread, collection_view: UiCollectionView) -> isize {
        let _ = collection_view;
        main.never()
    }
}

/// `any UIKit.UICollectionViewDataSourcePrefetching`.
#[cfg_attr(
    rydshift,
    rydshift_tool::apple(protocol = "UIKit.UICollectionViewDataSourcePrefetching", main_actor)
)]
pub struct AnyUiCollectionViewDataSourcePrefetching {
    pub(crate) absent: Absent,
    /// Keeps the value on the main thread, which made it.
    local: PhantomData<*const ()>,
}

impl Clone for AnyUiCollectionViewDataSourcePrefetching {
    #[cfg_attr(rydshift, rydshift_tool::apple(identity))]
    fn clone(&self) -> Self {
        let _ = self.local;
        match self.absent {}
    }
}

impl AnyUiCollectionViewDataSourcePrefetching {
    /// Whether `other` is the same object.
    #[cfg_attr(rydshift, rydshift_tool::apple(identical))]
    pub fn identical(&self, other: &AnyUiCollectionViewDataSourcePrefetching) -> bool {
        let _ = other;
        match self.absent {}
    }
}

impl AnyUiCollectionViewDataSourcePrefetching {
    /// An object that conforms to `UIKit.UICollectionViewDataSourcePrefetching` by `value`'s impl of `UiCollectionViewDataSourcePrefetching`, holding `value` until
    /// the platform and Rust let go of it.
    #[cfg_attr(rydshift, rydshift_tool::apple(adapt))]
    pub fn new<T: UiCollectionViewDataSourcePrefetching>(
        main: MainThread,
        value: T,
    ) -> AnyUiCollectionViewDataSourcePrefetching {
        let _ = value;
        main.never()
    }
}

/// `UIKit.UICollectionViewDataSourcePrefetching`, which a type conforms to through an adapter: `AnyUiCollectionViewDataSourcePrefetching::new`.
#[cfg_attr(
    rydshift,
    rydshift_tool::apple(adapter = "UIKit.UICollectionViewDataSourcePrefetching")
)]
pub trait UiCollectionViewDataSourcePrefetching: Sized + 'static {
    /// `UIKit.UICollectionViewDataSourcePrefetching.collectionView(_:cancelPrefetchingForItemsAt:)`.
    #[cfg_attr(
        rydshift,
        rydshift_tool::apple(requirement = "collectionView(_:cancelPrefetchingForItemsAt:)")
    )]
    fn collection_view_cancel_prefetching_for_items_at(
        &self,
        main: MainThread,
        collection_view: UiCollectionView,
        index_paths: Vec<IndexPath>,
    ) {
        let _ = (collection_view, index_paths);
        main.never()
    }

    /// `UIKit.UICollectionViewDataSourcePrefetching.collectionView(_:prefetchItemsAt:)`.
    #[cfg_attr(
        rydshift,
        rydshift_tool::apple(requirement = "collectionView(_:prefetchItemsAt:)")
    )]
    fn collection_view_prefetch_items_at(
        &self,
        main: MainThread,
        collection_view: UiCollectionView,
        index_paths: Vec<IndexPath>,
    );
}

/// `any UIKit.UICollectionViewDelegate`.
#[cfg_attr(
    rydshift,
    rydshift_tool::apple(protocol = "UIKit.UICollectionViewDelegate", main_actor)
)]
pub struct AnyUiCollectionViewDelegate {
    pub(crate) absent: Absent,
    /// Keeps the value on the main thread, which made it.
    local: PhantomData<*const ()>,
}

impl Clone for AnyUiCollectionViewDelegate {
    #[cfg_attr(rydshift, rydshift_tool::apple(identity))]
    fn clone(&self) -> Self {
        let _ = self.local;
        match self.absent {}
    }
}

impl AnyUiCollectionViewDelegate {
    /// Whether `other` is the same object.
    #[cfg_attr(rydshift, rydshift_tool::apple(identical))]
    pub fn identical(&self, other: &AnyUiCollectionViewDelegate) -> bool {
        let _ = other;
        match self.absent {}
    }
}
