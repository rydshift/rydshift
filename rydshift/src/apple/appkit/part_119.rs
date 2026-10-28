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

    optional_requirement!("numberOfSections(in:)" fn number_of_sections(&self, main: MainThread, collection_view: NsCollectionView) -> isize);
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
    optional_requirement!("collectionView(_:acceptDrop:index:dropOperation:)" fn collection_view_accept_drop_index_drop_operation(&self, main: MainThread, collection_view: NsCollectionView, dragging_info: AnyNsDraggingInfo, index: isize, drop_operation: NsCollectionViewDropOperation) -> bool);
    optional_requirement!("collectionView(_:acceptDrop:indexPath:dropOperation:)" fn collection_view_accept_drop_index_path_drop_operation(&self, main: MainThread, collection_view: NsCollectionView, dragging_info: AnyNsDraggingInfo, index_path: IndexPath, drop_operation: NsCollectionViewDropOperation) -> bool);
    optional_requirement!("collectionView(_:didEndDisplaying:forRepresentedObjectAt:)" fn collection_view_did_end_displaying_for_represented_object_at(&self, main: MainThread, collection_view: NsCollectionView, item: NsCollectionViewItem, index_path: IndexPath));
    optional_requirement!("collectionView(_:draggingSession:endedAt:dragOperation:)" fn collection_view_dragging_session_ended_at_drag_operation(&self, main: MainThread, collection_view: NsCollectionView, session: NsDraggingSession, screen_point: CgPoint, operation: NsDragOperation));
    optional_requirement!("collectionView(_:pasteboardWriterForItemAt:)" fn collection_view_pasteboard_writer_for_item_at(&self, main: MainThread, collection_view: NsCollectionView, index_path: IndexPath) -> Option<AnyNsPasteboardWriting>);
    optional_requirement!("collectionView(_:transitionLayoutForOldLayout:newLayout:)" fn collection_view_transition_layout_for_old_layout_new_layout(&self, main: MainThread, collection_view: NsCollectionView, from_layout: NsCollectionViewLayout, to_layout: NsCollectionViewLayout) -> NsCollectionViewTransitionLayout);
    optional_requirement!("collectionView(_:updateDraggingItemsForDrag:)" fn collection_view_update_dragging_items_for_drag(&self, main: MainThread, collection_view: NsCollectionView, dragging_info: AnyNsDraggingInfo));
    optional_requirement!("collectionView(_:willDisplay:forRepresentedObjectAt:)" fn collection_view_will_display_for_represented_object_at(&self, main: MainThread, collection_view: NsCollectionView, item: NsCollectionViewItem, index_path: IndexPath));
}

/// `any AppKit.NSCollectionViewDelegateFlowLayout`.
#[cfg_attr(
    rydshift,
    rydshift_tool::apple(protocol = "AppKit.NSCollectionViewDelegateFlowLayout")
)]
pub struct AnyNsCollectionViewDelegateFlowLayout {
    pub(crate) absent: Absent,
}

impl Clone for AnyNsCollectionViewDelegateFlowLayout {
    #[cfg_attr(rydshift, rydshift_tool::apple(identity))]
    fn clone(&self) -> Self {
        match self.absent {}
    }
}

impl AnyNsCollectionViewDelegateFlowLayout {
    /// Whether `other` is the same object.
    #[cfg_attr(rydshift, rydshift_tool::apple(identical))]
    pub fn identical(&self, other: &AnyNsCollectionViewDelegateFlowLayout) -> bool {
        let _ = other;
        match self.absent {}
    }
}

impl AnyNsCollectionViewDelegateFlowLayout {
    /// An object that conforms to `AppKit.NSCollectionViewDelegateFlowLayout` by `value`'s impl of `NsCollectionViewDelegateFlowLayout`, holding `value` until
    /// the platform and Rust let go of it.
    #[cfg_attr(rydshift, rydshift_tool::apple(adapt))]
    pub fn new<T: NsCollectionViewDelegateFlowLayout>(
        main: MainThread,
        value: T,
    ) -> AnyNsCollectionViewDelegateFlowLayout {
        let _ = value;
        main.never()
    }
}
