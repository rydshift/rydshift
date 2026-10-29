// AppKit, the Mac's interface.
//
// Written by `tooling/apple/` from the symbol graphs of Xcode build 17F42's SDKs:
// `pixi run generate:apple` writes it again; never edit it.

impl AnyNsCollectionViewDataSource {
    /// An object that conforms to `AppKit.NSCollectionViewDataSource` by `value`'s impl of `NsCollectionViewDataSource`, holding `value` until
    /// the platform and Rust let go of it.
    #[cfg_attr(rydshift, rydshift_tool::apple(adapt))]
    pub fn new<T: NsCollectionViewDataSource>(
        main: MainThread,
        value: T,
    ) -> AnyNsCollectionViewDataSource {
        let _ = value;
        main.never()
    }
}

/// `AppKit.NSCollectionViewDataSource`, which a type conforms to through an adapter: `AnyNsCollectionViewDataSource::new`.
#[cfg_attr(
    rydshift,
    rydshift_tool::apple(adapter = "AppKit.NSCollectionViewDataSource")
)]
pub trait NsCollectionViewDataSource: Sized + 'static {
    /// `AppKit.NSCollectionViewDataSource.collectionView(_:itemForRepresentedObjectAt:)`.
    #[cfg_attr(
        rydshift,
        rydshift_tool::apple(requirement = "collectionView(_:itemForRepresentedObjectAt:)")
    )]
    fn collection_view_item_for_represented_object_at(
        &self,
        main: MainThread,
        collection_view: NsCollectionView,
        index_path: IndexPath,
    ) -> NsCollectionViewItem;

    /// `AppKit.NSCollectionViewDataSource.collectionView(_:numberOfItemsInSection:)`.
    #[cfg_attr(
        rydshift,
        rydshift_tool::apple(requirement = "collectionView(_:numberOfItemsInSection:)")
    )]
    fn collection_view_number_of_items_in_section(
        &self,
        main: MainThread,
        collection_view: NsCollectionView,
        section: isize,
    ) -> isize;

    /// `AppKit.NSCollectionViewDataSource.numberOfSections(in:)`.
    #[cfg_attr(rydshift, rydshift_tool::apple(requirement = "numberOfSections(in:)"))]
    fn number_of_sections(&self, main: MainThread, collection_view: NsCollectionView) -> isize {
        let _ = collection_view;
        main.never()
    }
}

/// `any AppKit.NSCollectionViewDelegate`.
#[cfg_attr(
    rydshift,
    rydshift_tool::apple(protocol = "AppKit.NSCollectionViewDelegate")
)]
pub struct AnyNsCollectionViewDelegate {
    pub(crate) absent: Absent,
}

impl Clone for AnyNsCollectionViewDelegate {
    #[cfg_attr(rydshift, rydshift_tool::apple(identity))]
    fn clone(&self) -> Self {
        match self.absent {}
    }
}

impl AnyNsCollectionViewDelegate {
    /// Whether `other` is the same object.
    #[cfg_attr(rydshift, rydshift_tool::apple(identical))]
    pub fn identical(&self, other: &AnyNsCollectionViewDelegate) -> bool {
        let _ = other;
        match self.absent {}
    }
}

impl AnyNsCollectionViewDelegate {
    /// An object that conforms to `AppKit.NSCollectionViewDelegate` by `value`'s impl of `NsCollectionViewDelegate`, holding `value` until
    /// the platform and Rust let go of it.
    #[cfg_attr(rydshift, rydshift_tool::apple(adapt))]
    pub fn new<T: NsCollectionViewDelegate>(
        main: MainThread,
        value: T,
    ) -> AnyNsCollectionViewDelegate {
        let _ = value;
        main.never()
    }
}

/// `AppKit.NSCollectionViewDelegate`, which a type conforms to through an adapter: `AnyNsCollectionViewDelegate::new`.
#[cfg_attr(
    rydshift,
    rydshift_tool::apple(adapter = "AppKit.NSCollectionViewDelegate")
)]
pub trait NsCollectionViewDelegate: Sized + 'static {
    /// `AppKit.NSCollectionViewDelegate.collectionView(_:acceptDrop:index:dropOperation:)`.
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

    /// `AppKit.NSCollectionViewDelegate.collectionView(_:acceptDrop:indexPath:dropOperation:)`.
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

    /// `AppKit.NSCollectionViewDelegate.collectionView(_:didEndDisplaying:forRepresentedObjectAt:)`.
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

    /// `AppKit.NSCollectionViewDelegate.collectionView(_:draggingSession:endedAt:dragOperation:)`.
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

    /// `AppKit.NSCollectionViewDelegate.collectionView(_:pasteboardWriterForItemAt:)`.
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

    /// `AppKit.NSCollectionViewDelegate.collectionView(_:transitionLayoutForOldLayout:newLayout:)`.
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

    /// `AppKit.NSCollectionViewDelegate.collectionView(_:updateDraggingItemsForDrag:)`.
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

    /// `AppKit.NSCollectionViewDelegate.collectionView(_:willDisplay:forRepresentedObjectAt:)`.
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
