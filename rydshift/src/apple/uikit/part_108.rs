// UIKit, the interface of iOS and Mac Catalyst.
//
// Written by `tooling/apple/` from the symbol graphs of Xcode build 17F42's SDKs:
// `pixi run generate:apple` writes it again; never edit it.

impl UiCollectionViewDiffableDataSourceReference {
    /// `UIKit.UICollectionViewDiffableDataSourceReference.collectionView(_:viewForSupplementaryElementOfKind:at:)`.
    #[cfg_attr(
        rydshift,
        rydshift_tool::apple(method = "collectionView(_:viewForSupplementaryElementOfKind:at:)")
    )]
    pub fn collection_view_view_for_supplementary_element_of_kind_at(
        &self,
        collection_view: &UiCollectionView,
        kind: &str,
        index_path: &IndexPath,
    ) -> UiCollectionReusableView {
        let _ = (collection_view, kind, index_path);
        match self.absent {}
    }

    /// `UIKit.UICollectionViewDiffableDataSourceReference.collectionView(_:canMoveItemAt:)`.
    #[cfg_attr(
        rydshift,
        rydshift_tool::apple(method = "collectionView(_:canMoveItemAt:)")
    )]
    pub fn collection_view_can_move_item_at(
        &self,
        collection_view: &UiCollectionView,
        index_path: &IndexPath,
    ) -> bool {
        let _ = (collection_view, index_path);
        match self.absent {}
    }

    /// `UIKit.UICollectionViewDiffableDataSourceReference.collectionView(_:moveItemAt:to:)`.
    #[cfg_attr(
        rydshift,
        rydshift_tool::apple(method = "collectionView(_:moveItemAt:to:)")
    )]
    pub fn collection_view_move_item_at_to(
        &self,
        collection_view: &UiCollectionView,
        source_index_path: &IndexPath,
        destination_index_path: &IndexPath,
    ) {
        let _ = (collection_view, source_index_path, destination_index_path);
        match self.absent {}
    }

    /// `UIKit.UICollectionViewDiffableDataSourceReference.indexTitles(for:)`.
    #[cfg_attr(rydshift, rydshift_tool::apple(method = "indexTitles(for:)"))]
    pub fn index_titles(&self, collection_view: &UiCollectionView) -> Option<Vec<String>> {
        let _ = collection_view;
        match self.absent {}
    }

    /// `UIKit.UICollectionViewDiffableDataSourceReference.collectionView(_:indexPathForIndexTitle:at:)`.
    #[cfg_attr(
        rydshift,
        rydshift_tool::apple(method = "collectionView(_:indexPathForIndexTitle:at:)")
    )]
    pub fn collection_view_index_path_for_index_title_at(
        &self,
        collection_view: &UiCollectionView,
        title: &str,
        index: isize,
    ) -> IndexPath {
        let _ = (collection_view, title, index);
        match self.absent {}
    }
}

/// `UIKit.UICollectionViewDropPlaceholder`.
#[cfg_attr(
    rydshift,
    rydshift_tool::apple(class = "UIKit.UICollectionViewDropPlaceholder", main_actor)
)]
pub struct UiCollectionViewDropPlaceholder {
    pub(crate) absent: Absent,
    /// Keeps the value on the main thread, which made it.
    local: PhantomData<*const ()>,
}

impl Clone for UiCollectionViewDropPlaceholder {
    #[cfg_attr(rydshift, rydshift_tool::apple(identity))]
    fn clone(&self) -> Self {
        let _ = self.local;
        match self.absent {}
    }
}

impl UiCollectionViewDropPlaceholder {
    /// The value as a `UIKit.UICollectionViewPlaceholder`, a class it descends from.
    #[cfg_attr(rydshift, rydshift_tool::apple(upcast))]
    pub fn as_ui_collection_view_placeholder(&self) -> UiCollectionViewPlaceholder {
        match self.absent {}
    }

    /// The value as a `ObjectiveC.NSObject`, a class it descends from.
    #[cfg_attr(rydshift, rydshift_tool::apple(upcast))]
    pub fn as_ns_object(&self) -> NsObject {
        match self.absent {}
    }

    /// The value, where `object` is a `UIKit.UICollectionViewDropPlaceholder`.
    #[cfg_attr(rydshift, rydshift_tool::apple(downcast))]
    pub fn downcast(object: &NsObject) -> Option<UiCollectionViewDropPlaceholder> {
        let _ = object;
        None
    }

    /// Whether `other` is the same object.
    #[cfg_attr(rydshift, rydshift_tool::apple(identical))]
    pub fn identical(&self, other: &UiCollectionViewDropPlaceholder) -> bool {
        let _ = other;
        match self.absent {}
    }
}

impl UiCollectionViewDropPlaceholder {
    /// `UIKit.UICollectionViewDropPlaceholder.init(insertionIndexPath:reuseIdentifier:)`.
    #[cfg_attr(
        rydshift,
        rydshift_tool::apple(init = "init(insertionIndexPath:reuseIdentifier:)")
    )]
    pub fn with_insertion_index_path_reuse_identifier(
        main: MainThread,
        insertion_index_path: &IndexPath,
        reuse_identifier: &str,
    ) -> UiCollectionViewDropPlaceholder {
        let _ = (insertion_index_path, reuse_identifier);
        main.never()
    }
}

/// `UIKit.UICollectionViewDropProposal`.
#[cfg_attr(
    rydshift,
    rydshift_tool::apple(class = "UIKit.UICollectionViewDropProposal", main_actor)
)]
pub struct UiCollectionViewDropProposal {
    pub(crate) absent: Absent,
    /// Keeps the value on the main thread, which made it.
    local: PhantomData<*const ()>,
}

impl Clone for UiCollectionViewDropProposal {
    #[cfg_attr(rydshift, rydshift_tool::apple(identity))]
    fn clone(&self) -> Self {
        let _ = self.local;
        match self.absent {}
    }
}

impl UiCollectionViewDropProposal {
    /// The value as a `UIKit.UIDropProposal`, a class it descends from.
    #[cfg_attr(rydshift, rydshift_tool::apple(upcast))]
    pub fn as_ui_drop_proposal(&self) -> UiDropProposal {
        match self.absent {}
    }

    /// The value as a `ObjectiveC.NSObject`, a class it descends from.
    #[cfg_attr(rydshift, rydshift_tool::apple(upcast))]
    pub fn as_ns_object(&self) -> NsObject {
        match self.absent {}
    }

    /// The value, where `object` is a `UIKit.UICollectionViewDropProposal`.
    #[cfg_attr(rydshift, rydshift_tool::apple(downcast))]
    pub fn downcast(object: &NsObject) -> Option<UiCollectionViewDropProposal> {
        let _ = object;
        None
    }

    /// Whether `other` is the same object.
    #[cfg_attr(rydshift, rydshift_tool::apple(identical))]
    pub fn identical(&self, other: &UiCollectionViewDropProposal) -> bool {
        let _ = other;
        match self.absent {}
    }
}

impl UiCollectionViewDropProposal {
    /// `UIKit.UICollectionViewDropProposal.init(operation:intent:)`.
    #[cfg_attr(rydshift, rydshift_tool::apple(init = "init(operation:intent:)"))]
    pub fn with_operation_intent(
        main: MainThread,
        operation: UiDropOperation,
        intent: UiCollectionViewDropProposalIntent,
    ) -> UiCollectionViewDropProposal {
        let _ = (operation, intent);
        main.never()
    }

    /// `UIKit.UICollectionViewDropProposal.intent`.
    #[cfg_attr(rydshift, rydshift_tool::apple(property = "intent"))]
    pub fn intent(&self) -> UiCollectionViewDropProposalIntent {
        match self.absent {}
    }

    /// `UIKit.UICollectionViewDropProposal.init(operation:)`.
    #[cfg_attr(rydshift, rydshift_tool::apple(init = "init(operation:)"))]
    pub fn with_operation(
        main: MainThread,
        operation: UiDropOperation,
    ) -> UiCollectionViewDropProposal {
        let _ = operation;
        main.never()
    }
}

/// `UIKit.UICollectionViewDropProposal.Intent`.
#[cfg_attr(
    rydshift,
    rydshift_tool::apple(cases = "UIKit.UICollectionViewDropProposal.Intent")
)]
#[derive(Clone, Copy, PartialEq, Eq, Hash, Debug)]
pub enum UiCollectionViewDropProposalIntent {
    #[cfg_attr(rydshift, rydshift_tool::apple(case = "unspecified"))]
    Unspecified,
    #[cfg_attr(rydshift, rydshift_tool::apple(case = "insertAtDestinationIndexPath"))]
    InsertAtDestinationIndexPath,
    #[cfg_attr(
        rydshift,
        rydshift_tool::apple(case = "insertIntoDestinationIndexPath")
    )]
    InsertIntoDestinationIndexPath,
}
