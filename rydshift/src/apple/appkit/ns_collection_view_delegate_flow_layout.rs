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
    /// `AppKit.NSCollectionViewDelegateFlowLayout.collectionView(_:acceptDrop:index:dropOperation:)`.
    #[cfg_attr(
        rydshift,
        rydshift_tool::apple(requirement = "collectionView(_:acceptDrop:index:dropOperation:)")
    )]
    fn collection_view_accept_drop_index_drop_operation(
        &self,
        main: MainThread,
        collection_view: NsCollectionView,
        dragging_info: AnyNsDraggingInfo,
        index: isize,
        drop_operation: NsCollectionViewDropOperation,
    ) -> bool {
        let _ = (collection_view, dragging_info, index, drop_operation);
        main.never()
    }

    /// `AppKit.NSCollectionViewDelegateFlowLayout.collectionView(_:acceptDrop:indexPath:dropOperation:)`.
    #[cfg_attr(
        rydshift,
        rydshift_tool::apple(
            requirement = "collectionView(_:acceptDrop:indexPath:dropOperation:)"
        )
    )]
    fn collection_view_accept_drop_index_path_drop_operation(
        &self,
        main: MainThread,
        collection_view: NsCollectionView,
        dragging_info: AnyNsDraggingInfo,
        index_path: IndexPath,
        drop_operation: NsCollectionViewDropOperation,
    ) -> bool {
        let _ = (collection_view, dragging_info, index_path, drop_operation);
        main.never()
    }

    /// `AppKit.NSCollectionViewDelegateFlowLayout.collectionView(_:didEndDisplaying:forRepresentedObjectAt:)`.
    #[cfg_attr(
        rydshift,
        rydshift_tool::apple(
            requirement = "collectionView(_:didEndDisplaying:forRepresentedObjectAt:)"
        )
    )]
    fn collection_view_did_end_displaying_for_represented_object_at(
        &self,
        main: MainThread,
        collection_view: NsCollectionView,
        item: NsCollectionViewItem,
        index_path: IndexPath,
    ) {
        let _ = (collection_view, item, index_path);
        main.never()
    }

    /// `AppKit.NSCollectionViewDelegateFlowLayout.collectionView(_:draggingSession:endedAt:dragOperation:)`.
    #[cfg_attr(
        rydshift,
        rydshift_tool::apple(
            requirement = "collectionView(_:draggingSession:endedAt:dragOperation:)"
        )
    )]
    fn collection_view_dragging_session_ended_at_drag_operation(
        &self,
        main: MainThread,
        collection_view: NsCollectionView,
        session: NsDraggingSession,
        screen_point: CgPoint,
        operation: NsDragOperation,
    ) {
        let _ = (collection_view, session, screen_point, operation);
        main.never()
    }

    /// `AppKit.NSCollectionViewDelegateFlowLayout.collectionView(_:layout:insetForSectionAt:)`.
    #[cfg_attr(
        rydshift,
        rydshift_tool::apple(requirement = "collectionView(_:layout:insetForSectionAt:)")
    )]
    fn collection_view_layout_inset_for_section_at(
        &self,
        main: MainThread,
        collection_view: NsCollectionView,
        collection_view_layout: NsCollectionViewLayout,
        section: isize,
    ) -> NsEdgeInsets {
        let _ = (collection_view, collection_view_layout, section);
        main.never()
    }

    /// `AppKit.NSCollectionViewDelegateFlowLayout.collectionView(_:layout:referenceSizeForFooterInSection:)`.
    #[cfg_attr(
        rydshift,
        rydshift_tool::apple(
            requirement = "collectionView(_:layout:referenceSizeForFooterInSection:)"
        )
    )]
    fn collection_view_layout_reference_size_for_footer_in_section(
        &self,
        main: MainThread,
        collection_view: NsCollectionView,
        collection_view_layout: NsCollectionViewLayout,
        section: isize,
    ) -> CgSize {
        let _ = (collection_view, collection_view_layout, section);
        main.never()
    }

    /// `AppKit.NSCollectionViewDelegateFlowLayout.collectionView(_:layout:referenceSizeForHeaderInSection:)`.
    #[cfg_attr(
        rydshift,
        rydshift_tool::apple(
            requirement = "collectionView(_:layout:referenceSizeForHeaderInSection:)"
        )
    )]
    fn collection_view_layout_reference_size_for_header_in_section(
        &self,
        main: MainThread,
        collection_view: NsCollectionView,
        collection_view_layout: NsCollectionViewLayout,
        section: isize,
    ) -> CgSize {
        let _ = (collection_view, collection_view_layout, section);
        main.never()
    }

    /// `AppKit.NSCollectionViewDelegateFlowLayout.collectionView(_:layout:sizeForItemAt:)`.
    #[cfg_attr(
        rydshift,
        rydshift_tool::apple(requirement = "collectionView(_:layout:sizeForItemAt:)")
    )]
    fn collection_view_layout_size_for_item_at(
        &self,
        main: MainThread,
        collection_view: NsCollectionView,
        collection_view_layout: NsCollectionViewLayout,
        index_path: IndexPath,
    ) -> CgSize {
        let _ = (collection_view, collection_view_layout, index_path);
        main.never()
    }

    /// `AppKit.NSCollectionViewDelegateFlowLayout.collectionView(_:pasteboardWriterForItemAt:)`.
    #[cfg_attr(
        rydshift,
        rydshift_tool::apple(requirement = "collectionView(_:pasteboardWriterForItemAt:)")
    )]
    fn collection_view_pasteboard_writer_for_item_at(
        &self,
        main: MainThread,
        collection_view: NsCollectionView,
        index_path: IndexPath,
    ) -> Option<AnyNsPasteboardWriting> {
        let _ = (collection_view, index_path);
        main.never()
    }

    /// `AppKit.NSCollectionViewDelegateFlowLayout.collectionView(_:transitionLayoutForOldLayout:newLayout:)`.
    #[cfg_attr(
        rydshift,
        rydshift_tool::apple(
            requirement = "collectionView(_:transitionLayoutForOldLayout:newLayout:)"
        )
    )]
    fn collection_view_transition_layout_for_old_layout_new_layout(
        &self,
        main: MainThread,
        collection_view: NsCollectionView,
        from_layout: NsCollectionViewLayout,
        to_layout: NsCollectionViewLayout,
    ) -> NsCollectionViewTransitionLayout {
        let _ = (collection_view, from_layout, to_layout);
        main.never()
    }

    /// `AppKit.NSCollectionViewDelegateFlowLayout.collectionView(_:updateDraggingItemsForDrag:)`.
    #[cfg_attr(
        rydshift,
        rydshift_tool::apple(requirement = "collectionView(_:updateDraggingItemsForDrag:)")
    )]
    fn collection_view_update_dragging_items_for_drag(
        &self,
        main: MainThread,
        collection_view: NsCollectionView,
        dragging_info: AnyNsDraggingInfo,
    ) {
        let _ = (collection_view, dragging_info);
        main.never()
    }

    /// `AppKit.NSCollectionViewDelegateFlowLayout.collectionView(_:willDisplay:forRepresentedObjectAt:)`.
    #[cfg_attr(
        rydshift,
        rydshift_tool::apple(
            requirement = "collectionView(_:willDisplay:forRepresentedObjectAt:)"
        )
    )]
    fn collection_view_will_display_for_represented_object_at(
        &self,
        main: MainThread,
        collection_view: NsCollectionView,
        item: NsCollectionViewItem,
        index_path: IndexPath,
    ) {
        let _ = (collection_view, item, index_path);
        main.never()
    }
}
