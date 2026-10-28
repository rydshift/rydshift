// AppKit, the Mac's interface.
//
// Written by `tooling/apple/` from the symbol graphs of Xcode build 17F42's SDKs:
// `pixi run generate:apple` writes it again; never edit it.

/// `AppKit.NSCollectionViewDelegateFlowLayout`, which a type conforms to through an adapter: `AnyNsCollectionViewDelegateFlowLayout::new`.
#[cfg_attr(
    rydshift,
    rydshift_tool::apple(adapter = "AppKit.NSCollectionViewDelegateFlowLayout")
)]
pub trait NsCollectionViewDelegateFlowLayout: Sized + 'static {
    optional_requirement!("collectionView(_:acceptDrop:index:dropOperation:)" fn collection_view_accept_drop_index_drop_operation(&self, main: MainThread, collection_view: NsCollectionView, dragging_info: AnyNsDraggingInfo, index: isize, drop_operation: NsCollectionViewDropOperation) -> bool);
    optional_requirement!("collectionView(_:acceptDrop:indexPath:dropOperation:)" fn collection_view_accept_drop_index_path_drop_operation(&self, main: MainThread, collection_view: NsCollectionView, dragging_info: AnyNsDraggingInfo, index_path: IndexPath, drop_operation: NsCollectionViewDropOperation) -> bool);
    optional_requirement!("collectionView(_:didEndDisplaying:forRepresentedObjectAt:)" fn collection_view_did_end_displaying_for_represented_object_at(&self, main: MainThread, collection_view: NsCollectionView, item: NsCollectionViewItem, index_path: IndexPath));
    optional_requirement!("collectionView(_:draggingSession:endedAt:dragOperation:)" fn collection_view_dragging_session_ended_at_drag_operation(&self, main: MainThread, collection_view: NsCollectionView, session: NsDraggingSession, screen_point: CgPoint, operation: NsDragOperation));
    optional_requirement!("collectionView(_:layout:insetForSectionAt:)" fn collection_view_layout_inset_for_section_at(&self, main: MainThread, collection_view: NsCollectionView, collection_view_layout: NsCollectionViewLayout, section: isize) -> NsEdgeInsets);
    optional_requirement!("collectionView(_:layout:referenceSizeForFooterInSection:)" fn collection_view_layout_reference_size_for_footer_in_section(&self, main: MainThread, collection_view: NsCollectionView, collection_view_layout: NsCollectionViewLayout, section: isize) -> CgSize);
    optional_requirement!("collectionView(_:layout:referenceSizeForHeaderInSection:)" fn collection_view_layout_reference_size_for_header_in_section(&self, main: MainThread, collection_view: NsCollectionView, collection_view_layout: NsCollectionViewLayout, section: isize) -> CgSize);
    optional_requirement!("collectionView(_:layout:sizeForItemAt:)" fn collection_view_layout_size_for_item_at(&self, main: MainThread, collection_view: NsCollectionView, collection_view_layout: NsCollectionViewLayout, index_path: IndexPath) -> CgSize);
    optional_requirement!("collectionView(_:pasteboardWriterForItemAt:)" fn collection_view_pasteboard_writer_for_item_at(&self, main: MainThread, collection_view: NsCollectionView, index_path: IndexPath) -> Option<AnyNsPasteboardWriting>);
    optional_requirement!("collectionView(_:transitionLayoutForOldLayout:newLayout:)" fn collection_view_transition_layout_for_old_layout_new_layout(&self, main: MainThread, collection_view: NsCollectionView, from_layout: NsCollectionViewLayout, to_layout: NsCollectionViewLayout) -> NsCollectionViewTransitionLayout);
    optional_requirement!("collectionView(_:updateDraggingItemsForDrag:)" fn collection_view_update_dragging_items_for_drag(&self, main: MainThread, collection_view: NsCollectionView, dragging_info: AnyNsDraggingInfo));
    optional_requirement!("collectionView(_:willDisplay:forRepresentedObjectAt:)" fn collection_view_will_display_for_represented_object_at(&self, main: MainThread, collection_view: NsCollectionView, item: NsCollectionViewItem, index_path: IndexPath));
}

/// `AppKit.NSCollectionViewDiffableDataSourceReference`.
#[cfg_attr(
    rydshift,
    rydshift_tool::apple(class = "AppKit.NSCollectionViewDiffableDataSourceReference")
)]
pub struct NsCollectionViewDiffableDataSourceReference {
    pub(crate) absent: Absent,
}

impl Clone for NsCollectionViewDiffableDataSourceReference {
    #[cfg_attr(rydshift, rydshift_tool::apple(identity))]
    fn clone(&self) -> Self {
        match self.absent {}
    }
}

impl NsCollectionViewDiffableDataSourceReference {
    /// The value as a `ObjectiveC.NSObject`, a class it descends from.
    #[cfg_attr(rydshift, rydshift_tool::apple(upcast))]
    pub fn as_ns_object(&self) -> NsObject {
        match self.absent {}
    }

    /// The value, where `object` is a `AppKit.NSCollectionViewDiffableDataSourceReference`.
    #[cfg_attr(rydshift, rydshift_tool::apple(downcast))]
    pub fn downcast(object: &NsObject) -> Option<NsCollectionViewDiffableDataSourceReference> {
        let _ = object;
        None
    }

    /// Whether `other` is the same object.
    #[cfg_attr(rydshift, rydshift_tool::apple(identical))]
    pub fn identical(&self, other: &NsCollectionViewDiffableDataSourceReference) -> bool {
        let _ = other;
        match self.absent {}
    }
}

impl NsCollectionViewDiffableDataSourceReference {
    /// `AppKit.NSCollectionViewDiffableDataSourceReference.snapshot()`.
    #[cfg_attr(rydshift, rydshift_tool::apple(method = "snapshot()"))]
    pub fn snapshot(&self) -> NsDiffableDataSourceSnapshotReference {
        match self.absent {}
    }

    /// `AppKit.NSCollectionViewDiffableDataSourceReference.applySnapshot(_:animatingDifferences:)`.
    #[cfg_attr(
        rydshift,
        rydshift_tool::apple(method = "applySnapshot(_:animatingDifferences:)")
    )]
    pub fn apply_snapshot(
        &self,
        snapshot: &NsDiffableDataSourceSnapshotReference,
        animating_differences: bool,
    ) {
        let _ = (snapshot, animating_differences);
        match self.absent {}
    }

    /// `AppKit.NSCollectionViewDiffableDataSourceReference.indexPath(forItemIdentifier:)`.
    #[cfg_attr(
        rydshift,
        rydshift_tool::apple(method = "indexPath(forItemIdentifier:)")
    )]
    pub fn index_path(&self, identifier: &NsObject) -> Option<IndexPath> {
        let _ = identifier;
        match self.absent {}
    }

    /// `AppKit.NSCollectionViewDiffableDataSourceReference.collectionView(_:numberOfItemsInSection:)`.
    #[cfg_attr(
        rydshift,
        rydshift_tool::apple(method = "collectionView(_:numberOfItemsInSection:)", main_actor)
    )]
    pub fn collection_view_number_of_items_in_section(
        &self,
        main: MainThread,
        collection_view: &NsCollectionView,
        section: isize,
    ) -> isize {
        let _ = (collection_view, section);
        main.never()
    }

    /// `AppKit.NSCollectionViewDiffableDataSourceReference.collectionView(_:itemForRepresentedObjectAt:)`.
    #[cfg_attr(
        rydshift,
        rydshift_tool::apple(method = "collectionView(_:itemForRepresentedObjectAt:)", main_actor)
    )]
    pub fn collection_view_item_for_represented_object_at(
        &self,
        main: MainThread,
        collection_view: &NsCollectionView,
        index_path: &IndexPath,
    ) -> NsCollectionViewItem {
        let _ = (collection_view, index_path);
        main.never()
    }

    /// `AppKit.NSCollectionViewDiffableDataSourceReference.numberOfSections(in:)`.
    #[cfg_attr(
        rydshift,
        rydshift_tool::apple(method = "numberOfSections(in:)", main_actor)
    )]
    pub fn number_of_sections(
        &self,
        main: MainThread,
        collection_view: &NsCollectionView,
    ) -> isize {
        let _ = collection_view;
        main.never()
    }
}

/// `AppKit.NSCollectionView.DropOperation`.
#[cfg_attr(
    rydshift,
    rydshift_tool::apple(raw = "AppKit.NSCollectionView.DropOperation")
)]
#[derive(Clone, Copy, PartialEq, Eq, Hash, Debug)]
pub struct NsCollectionViewDropOperation(pub isize);

impl NsCollectionViewDropOperation {
    /// `AppKit.NSCollectionView.DropOperation.on`.
    pub const ON: NsCollectionViewDropOperation = NsCollectionViewDropOperation(0);

    /// `AppKit.NSCollectionView.DropOperation.before`.
    pub const BEFORE: NsCollectionViewDropOperation = NsCollectionViewDropOperation(1);
}
